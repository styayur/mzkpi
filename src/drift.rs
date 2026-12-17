use crate::*;
use provider::ModelProvider;
use rand::{Rng, seq::SliceRandom};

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
    let err = "expected one word suggestion, try /drift";
    let calls = msg["tool_calls"].as_array().ok_or(err)?;
    if calls.len() != 1
        || calls[0]["function"]["name"] != "suggest_words"
        || !msg["refusal"].is_null()
        || !msg["function_call"].is_null()
    {
        return Err(err);
    }
    let args = &calls[0]["function"]["arguments"];
    let words: Suggestion = match args.as_str() {
        Some(s) => serde_json::from_str(s),
        None => serde_json::from_value(args.clone()),
    }
    .map_err(|_| err)?;
    parse(&words.query)
}

impl agent::Session {
    pub async fn journey(&mut self, t: &Mzk<'_>, line: &str) -> Option<Result<Value>> {
        let line = line.trim();
        let (cmd, arg) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let arg = arg.trim();
        if !matches!(
            cmd,
            "/drift" | "/near" | "/far" | "/imagine" | "/jamendo" | "沿着听" | "走远点" | "随风听"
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
        if (far || near) && !arg.is_empty() {
            return Err("use /drift with a new cue");
        }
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
            let mut words = imagine(t.cfg, scene).await?;
            if let Some(a) = anchor
                && !words.iter().any(|w| w.eq_ignore_ascii_case(a))
            {
                words.truncate(3);
                words.push(a.to_owned());
            }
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
        let wander =
            far || cues.is_empty() || (!near && arg.is_empty() && rand::rng().random_ratio(1, 4));
        let mut order = if wander {
            vec![String::new()]
        } else {
            cues.clone()
        };
        order.shuffle(&mut rand::rng());
        let excluded = far && self.recent.last().is_some_and(|r| !r.artist_id.is_empty());
        let mut out = t.drift(&order, far, &mut self.recent).await?;
        let term = out["matched"].as_str().unwrap_or_default().to_owned();
        out["route"] = json!(if excluded {
            "open library, different artist".into()
        } else if wander {
            "open library".into()
        } else {
            format!("literal match “{term}”")
        });
        out["cues"] = json!(cues);
        self.cues = cues;
        self.filter = (!term.is_empty()).then_some(term);
        Ok(out)
    }
}
