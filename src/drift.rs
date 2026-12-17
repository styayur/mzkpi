use crate::*;
use provider::ModelProvider;
use rand::seq::SliceRandom;

fn parse(s: &str) -> Result<Vec<String>> {
    let mut terms = Vec::new();
    for term in s.split('|').map(str::trim) {
        if term.is_empty()
            || term.chars().count() > 64
            || term.contains(char::is_control)
            || terms.len() == 4
        {
            return Err("use one to four short cues separated by |");
        }
        if !terms.iter().any(|t: &String| t.eq_ignore_ascii_case(term)) {
            terms.push(term.to_owned());
        }
    }
    Ok(terms)
}

fn expand(s: &str) -> Result<Vec<String>> {
    let words = match s.to_lowercase().as_str() {
        "夜晚" | "夜" | "night" => "夜|night|moon|月",
        "雨天" | "rain" => "雨|rain|storm|水",
        "安静" | "quiet" => "静|quiet|calm|ambient",
        "紧张" | "tension" => "悬疑|suspense|frantic|battle",
        "爵士" | "jazz" => "爵士|jazz|swing|blues",
        "钢琴" | "piano" => "钢琴|piano|键盘|keys",
        _ => s,
    };
    parse(words)
}

// Associations are hypotheses. Only machine-v1 can establish a hit.
// Keep these local even when the scene itself goes to a provider.
fn related(scene: &str) -> Vec<String> {
    let lower = scene.to_lowercase();
    let tokens = lower
        .split(|c: char| !c.is_alphanumeric())
        .collect::<Vec<_>>();
    let mut words = vec![];
    for (keys, candidates) in [
        ("海|ocean|sea|coast|waves|wave|tide", "sea|ocean|waves|海"),
        ("暴雨|storm|rain|雨", "storm|rain|雨"),
        ("夜|night|moon|月", "night|moon|月"),
        ("晨|黎明|dawn|sunrise|morning", "dawn|sunrise|晨"),
        ("山|mountains|mountain", "mountain|山"),
        ("冬|寒|winter", "winter|snow|冬"),
        ("战|战争|war|battle", "war|battle|战"),
        ("影|shadow|shadows", "shadow|影"),
        ("爱|love", "love|爱"),
        ("梦|dream|dreams", "dream|梦"),
        ("静|quiet|calm", "quiet|calm|静"),
    ] {
        if keys.split('|').any(|k| {
            if k.is_ascii() {
                tokens.contains(&k)
            } else {
                lower.contains(k)
            }
        }) {
            words.extend(candidates.split('|').map(String::from));
        }
    }
    words
}

// Only words derived from the current scene are eligible. Never invent an
// unrelated query just because it is frequent in the local collection.
fn grounded(scene: &str, labels: Option<&[String]>) -> Vec<String> {
    let mut terms = related(scene);
    if let Some(labels) = labels {
        let lower = scene.to_lowercase();
        for word in lower.split(|c: char| !c.is_alphanumeric()).take(32) {
            if (4..=64).contains(&word.chars().count())
                && !matches!(
                    word,
                    "with" | "from" | "into" | "that" | "this" | "like" | "some" | "music"
                )
            {
                terms.push(word.into())
            }
        }
        let count = |q: &String| labels.iter().filter(|l| l.contains(q)).count();
        terms.retain(|q| count(q) > 0);
        terms.sort_by_cached_key(count);
        let mut seen = std::collections::HashSet::new();
        terms.retain(|q| seen.insert(q.clone()));
    }
    terms
}

fn repair(words: &[String], labels: &[String]) -> Option<String> {
    if words
        .iter()
        .any(|w| labels.iter().any(|l| l.contains(&w.to_lowercase())))
    {
        return None;
    }
    for word in words {
        let lower = word.to_lowercase();
        if let Some(stem) = lower.strip_suffix('s')
            && stem.len() >= 4
            && stem.bytes().all(|b| b.is_ascii_alphabetic())
            && labels
                .iter()
                .any(|l| l.split(|c: char| !c.is_alphanumeric()).any(|w| w == stem))
        {
            return Some(stem.into());
        }
        if let Some(cue) = grounded(word, Some(labels)).into_iter().next() {
            return Some(cue);
        }
    }
    None
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Suggestion {
    query: String,
}

async fn imagine(p: &impl ModelProvider, scene: &str) -> Result<Vec<String>> {
    if scene.is_empty() || scene.len() > 1024 || scene.contains(char::is_control) {
        return Err("supply a short scene");
    }
    let prompt = "Call suggest_words with only one evocative English keyword for a music title, without punctuation or quotes.";
    let schema = json!([{"type":"function","function":{"name":"suggest_words","description":"Music action","parameters":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}}}]);
    let msg = p
        .next(
            &[
                json!({"role":"system","content":prompt}),
                json!({"role":"user","content":scene}),
            ],
            &schema,
        )
        .await?;
    if !msg["refusal"].is_null() || !msg["function_call"].is_null() {
        return Err("suggestion refused or conflicting");
    }
    let err = "invalid suggestion format";
    let calls = msg["tool_calls"].as_array().ok_or(err)?;
    if calls.len() != 1
        || calls[0]["function"]["name"] != "suggest_words"
        || (!calls[0]["type"].is_null() && calls[0]["type"] != "function")
    {
        return Err("unexpected suggestion tool");
    }
    let args = &calls[0]["function"]["arguments"];
    let words: Suggestion = match args.as_str() {
        Some(s) => serde_json::from_str(s),
        None => serde_json::from_value(args.clone()),
    }
    .map_err(|_| err)?;
    parse(&words.query).map_err(|_| err)
}

impl agent::Session {
    pub async fn journey(&mut self, t: &Mzk<'_>, line: &str) -> Option<Result<Value>> {
        let line = line.trim();
        let (cmd, arg) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let arg = arg.trim();
        if matches!(cmd, "/trail" | "/leave" | "/back" | "/distance") {
            return Some(self.trail.edit(cmd, arg, &mut self.cues, &mut self.filter));
        }
        if !matches!(
            cmd,
            "/associate"
                | "/drift"
                | "/near"
                | "/far"
                | "/imagine"
                | "/jamendo"
                | "沿着听"
                | "走远点"
                | "随风听"
        ) {
            return None;
        }
        Some(self.travel(t, cmd, arg).await)
    }
    async fn travel(&mut self, t: &Mzk<'_>, cmd: &str, arg: &str) -> Result<Value> {
        if cmd == "/jamendo" {
            if !t.online {
                return Err("requires --online and JAMENDO_CLIENT_ID");
            }
            return t
                .call("jamendo_music", json!({"query":arg}), &mut self.recent, "")
                .await;
        }
        if !t.machine.get() {
            return Err("exploration needs machine-v1");
        }
        let far = matches!(cmd, "/far" | "走远点");
        let near = matches!(cmd, "/near" | "沿着听");
        if (far || near || cmd == "随风听") && !arg.is_empty() {
            return Err("use /drift with a new cue");
        }
        let mut repaired = None;
        let mut primary = usize::MAX;
        let mut protocol_fallback = false;
        let cues = if cmd == "/imagine" {
            let (scene, anchor) = arg
                .split_once('|')
                .map_or((arg, None), |(s, a)| (s.trim(), Some(a.trim())));
            if anchor.is_some_and(|a| {
                a.is_empty()
                    || a.contains('|')
                    || a.chars().count() > 64
                    || a.contains(char::is_control)
            }) {
                return Err("use /imagine scene | one local cue");
            }
            let mut words = match imagine(t.cfg, scene).await {
                Ok(words) => words,
                Err(
                    "invalid suggestion format"
                    | "invalid Granite call array"
                    | "missing Granite call"
                    | "invalid Granite arguments"
                    | "invalid model JSON",
                ) if t.cfg.imagine_fallback && anchor.is_some() => {
                    protocol_fallback = true;
                    Vec::new()
                }
                Err(e) => return Err(e),
            };
            primary = words.len();
            let labels = if protocol_fallback {
                None
            } else {
                t.vocabulary().await?
            };
            if let Some(catalog) = &labels
                && let Some(cue) = repair(&words, catalog)
                && words.len() < if anchor.is_some() { 3 } else { 4 }
                && !anchor.is_some_and(|a| a.eq_ignore_ascii_case(&cue))
            {
                repaired = Some(cue.clone());
                words.push(cue);
            }
            if let Some(a) = anchor
                && !words.iter().any(|w| w.eq_ignore_ascii_case(a))
            {
                words.truncate(3);
                primary = primary.min(words.len());
                words.push(a.to_owned());
            }
            if !protocol_fallback {
                for cue in grounded(scene, labels.as_deref()) {
                    if words.len() == 4 {
                        break;
                    }
                    if !words.iter().any(|w| w.eq_ignore_ascii_case(&cue)) {
                        words.push(cue)
                    }
                }
            }
            words
        } else if cmd == "/associate" {
            if arg.is_empty() || arg.len() > 1024 || arg.contains(char::is_control) {
                return Err("supply a short scene");
            }
            let labels = t.vocabulary().await?;
            let mut words = grounded(arg, labels.as_deref());
            if words.is_empty() {
                words = parse(arg)?
            }
            words.truncate(4);
            words
        } else if !arg.is_empty() {
            expand(arg)?
        } else if self.cues.is_empty() {
            self.filter.iter().cloned().collect()
        } else {
            self.cues.clone()
        };
        if near && cues.is_empty() {
            return Err("start with /drift and a cue");
        }
        // A new cue always starts on topic. Only an open continuation can wander.
        let wander = far
            || cues.is_empty()
            || (!near && arg.is_empty() && self.trail.detour(&mut rand::rng()));
        let mut order = if wander {
            vec![String::new()]
        } else {
            cues.clone()
        };
        // A repair may overlap a true mzk hit even if the visible label did
        // not match (e.g. filename or normalized Unicode). Prefer original hits.
        let n = order.len().min(primary);
        order[..n].shuffle(&mut rand::rng());
        let away = far || (wander && !cues.is_empty());
        let excluded = away && self.recent.last().is_some_and(|r| !r.artist_id.is_empty());
        let mut out = t
            .drift(&order, away.then_some(cues.as_slice()), n, &mut self.recent)
            .await?;
        let term = out["matched"].as_str().unwrap_or_default().to_owned();
        out["route"] = json!(if excluded {
            "open library, different artist".into()
        } else if wander {
            "open library".into()
        } else {
            format!("literal match “{term}”")
        });
        if let Some(basis) = out["basis"].as_str() {
            out["route"] = json!(format!(
                "{} · {basis}",
                out["route"].as_str().unwrap_or_default()
            ));
        }
        let source = if protocol_fallback {
            "local_protocol_fallback"
        } else if repaired.as_ref() == Some(&term) {
            "ai_related"
        } else if !order[..n].contains(&term) && cmd == "/imagine" {
            "local_after_ai"
        } else if cmd == "/imagine" {
            "ai"
        } else if wander {
            "open"
        } else {
            "local"
        };
        out["source"] = json!(source);
        if cmd == "/imagine" {
            out["route"] = json!(format!("{source} · literal match “{term}”"));
        }
        out["cues"] = json!(cues);
        out["distance"] = json!(self.trail.distance());
        out["detour"] = json!(wander && !cues.is_empty());
        self.trail.remember(&cues);
        self.cues = cues;
        self.filter = (!term.is_empty()).then_some(term);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_filters_expansion_and_preserves_exact_hits() {
        let labels = vec!["misty mountain".to_string(), "waves 海".into()];
        assert_eq!(
            repair(&["mountains".into()], &labels).as_deref(),
            Some("mountain")
        );
        assert_eq!(repair(&["coast".into()], &labels).as_deref(), Some("waves"));
        assert_eq!(repair(&["coast".into(), "mist".into()], &labels), None);
        assert_eq!(repair(&["violin".into()], &labels), None);
        assert_eq!(grounded("misty castle", Some(&labels)), ["misty"]);
    }
}
