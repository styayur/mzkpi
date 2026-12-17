use crate::*;
use music::Row;
const NO_MATCH: &str = "no local matches, try /wider or mzk library add";
use std::{path::PathBuf, process::Stdio, time::Duration};

// The core owns the metadata retry. After it fails, suppress bursts in this
// process without ever replaying a command or blocking offline playback.
#[derive(Default)]
pub struct Backoff {
    until: std::cell::Cell<Option<tokio::time::Instant>>,
}
impl Backoff {
    fn check(&self, now: tokio::time::Instant) -> Result<()> {
        if self.until.get().is_some_and(|until| now < until) {
            return Err(
                "Jamendo cooling down after network failure or rate limit, try local playback",
            );
        }
        Ok(())
    }

    #[cfg(test)]
    fn failure(&self, stderr: &[u8], now: tokio::time::Instant) -> &'static str {
        self.report(stderr, now, None)
    }
    fn report(
        &self,
        stderr: &[u8],
        now: tokio::time::Instant,
        permit: Option<&cooldown::Permit>,
    ) -> &'static str {
        let s = std::str::from_utf8(stderr).unwrap_or("").trim();
        let hold = |seconds| {
            self.until.set(Some(now + Duration::from_secs(seconds)));
            if let Some(guard) = permit {
                guard.hold(seconds)
            }
        };
        if s.starts_with("mzk: Jamendo HTTP 429 ")
            || s.starts_with("mzk: Jamendo API error code 6 ")
        {
            hold(60);
            "Jamendo rate limited, wait at least one minute before another request"
        } else if s.starts_with("mzk: Jamendo API error code ")
            || s.starts_with("mzk: Jamendo HTTP 401 ")
            || s.starts_with("mzk: Jamendo HTTP 403 ")
        {
            "Jamendo rejected the request, check JAMENDO_CLIENT_ID and application status"
        } else if s.starts_with("mzk: Jamendo metadata timed out") {
            hold(5);
            "Jamendo metadata timeout, wait five seconds or use --random"
        } else if s.starts_with("mzk: Jamendo connection failed")
            || s.starts_with("mzk: Jamendo metadata interrupted")
            || ["408", "502", "503", "504"]
                .iter()
                .any(|code| s.starts_with(&format!("mzk: Jamendo HTTP {code}")))
        {
            hold(5);
            "Jamendo metadata connection interrupted or service unavailable, wait five seconds or use --random"
        } else if s.starts_with("mzk: Jamendo ") {
            "Jamendo metadata unavailable, check network or use --random"
        } else if s.starts_with("mzk: no playable, licensed") {
            "no eligible Jamendo match, try a different literal query"
        } else {
            "Jamendo playback unconfirmed, check mzk player status before retrying"
        }
    }
}

pub fn executable(var: &str, name: &str) -> Option<PathBuf> {
    let valid = |p: &PathBuf| {
        p.is_absolute()
            && p.is_file()
            && (!cfg!(windows) || p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")))
    };
    if let Some(path) = env::var_os(var) {
        return Some(PathBuf::from(path)).filter(valid);
    }
    env::split_paths(&env::var_os("PATH")?)
        .map(|p| p.join(format!("{name}{}", env::consts::EXE_SUFFIX)))
        .find(valid)
}
pub struct Mzk<'a> {
    pub cfg: &'a Config,
    pub dry: bool,
    pub policy: Exploration,
    pub machine: std::cell::Cell<bool>,
    pub recovery: std::cell::Cell<bool>,
    pub online: bool,
    pub backoff: Backoff,
}
impl Mzk<'_> {
    pub async fn player_version(&self) -> Result<String> {
        let path = executable("MZK_MPV", "mpv").ok_or("mpv missing, set MZK_MPV to mpv >= 0.40")?;
        let probe = |flag: &'static str| {
            let mut c = tokio::process::Command::new(&path);
            c.args(["--no-config", flag])
                .stdin(Stdio::null())
                .env_remove("OPENAI_API_KEY")
                .env_remove("JAMENDO_CLIENT_ID")
                .kill_on_drop(true);
            if !self.cfg.key_env.is_empty() {
                c.env_remove(&self.cfg.key_env);
            }
            async move {
                let out = tokio::time::timeout(Duration::from_secs(5), c.output())
                    .await
                    .map_err(|_| "mpv probe timeout")?
                    .map_err(|_| "cannot run mpv")?;
                if !out.status.success() {
                    return Err("mpv probe failed");
                }
                Ok(String::from_utf8_lossy(&out.stdout).into_owned())
            }
        };
        let info = probe("--version").await?;
        let v = info
            .lines()
            .find_map(|line| line.strip_prefix("mpv ")?.split_whitespace().next())
            .ok_or("unknown mpv version")?;
        if v.starts_with('v') && self.run(&["--version"]).await?.trim() == "mzk 0.1.0-alpha.2" {
            return Err("mzk Alpha 2 rejects mpv v-prefixed versions, use mzk Alpha 3");
        }
        let mut parts = v.strip_prefix('v').unwrap_or(v).split('.');
        if parts
            .next()
            .and_then(|n| n.parse::<u32>().ok())
            .zip(parts.next().and_then(|n| n.parse::<u32>().ok()))
            .is_none_or(|pair| pair < (0, 40))
        {
            return Err("requires mpv >= 0.40");
        }
        let options = probe("--list-options").await?;
        if !options.contains("--input-ipc-server") || !options.contains("--audio-device") {
            return Err("mpv missing IPC or audio options");
        }
        Ok(v.into())
    }
    async fn run(&self, args: &[&str]) -> Result<String> {
        let permit = if args[0] == "p" {
            self.backoff.check(tokio::time::Instant::now())?;
            cooldown::Permit::enter()?
        } else {
            None
        };
        let mut cmd = tokio::process::Command::new(
            executable("MZKPI_MZK", "mzk").ok_or("mzk missing or path invalid")?,
        );
        if !self.cfg.key_env.is_empty() {
            cmd.env_remove(&self.cfg.key_env);
        }
        cmd.env_remove("MZK_JAMENDO_RETRY");
        if args[0] == "p" && self.online && self.recovery.get() {
            cmd.env("MZK_JAMENDO_RETRY", "1");
        }
        if args[0] != "p" {
            cmd.env_remove("JAMENDO_CLIENT_ID");
        }
        cmd.env_remove("OPENAI_API_KEY")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .args(args);
        let deadline = if args[0] == "p" { 45 } else { 35 };
        if let Some(guard) = &permit {
            guard.hold(deadline);
        }
        let out = tokio::time::timeout(Duration::from_secs(deadline), cmd.output())
            .await
            .map_err(|_| "mzk timeout, check player status")?
            .map_err(|_| "cannot start mzk")?;
        if let Some(guard) = &permit {
            guard.complete();
        }
        if !out.status.success()
            && args[0] == "machine-v1"
            && serde_json::from_slice::<Value>(&out.stdout).is_ok_and(|v| v["ok"] == true)
        {
            return Err("mzk failed with conflicting response");
        }
        if !out.status.success() && args[0] != "machine-v1" {
            return Err(match args[0] {
                "player" => "player operation failed",
                "p" => {
                    self.backoff
                        .report(&out.stderr, tokio::time::Instant::now(), permit.as_ref())
                }
                "local" => "check library and mpv >= 0.40",
                _ => "mzk command failed",
            });
        }
        String::from_utf8(out.stdout).map_err(|_| "invalid mzk output")
    }
    async fn rpc(&self, request: Value) -> Result<Value> {
        let raw = self.run(&["machine-v1", &request.to_string()]).await?;
        let msg: Value = serde_json::from_str(&raw).map_err(|_| "invalid mzk machine response")?;
        if msg["api"] != 1 {
            return Err("unsupported mzk protocol");
        }
        if msg["ok"] != true || !msg["result"].is_object() {
            return Err(match msg["error"].as_str() {
                Some("no_match") => NO_MATCH,
                Some("ambiguous") => "ambiguous title, specify Artist — Title",
                Some("stale") => "library changed, request a new selection",
                Some("playback_unconfirmed") => "playback unconfirmed, check player status and mpv",
                _ => "mzk machine operation failed",
            });
        }
        Ok(msg["result"].clone())
    }
    pub async fn probe(&self) -> Result<String> {
        self.recovery.set(false);
        let version = self.run(&["--version"]).await?;
        let v = version.trim().strip_prefix("mzk ").ok_or("requires mzk")?;
        if v == "0.1.0-alpha.2" {
            self.machine.set(false);
            return Ok(v.into());
        }
        let caps = self
            .rpc(json!({"op":"capabilities"}))
            .await
            .map_err(|_| "requires machine-v1 or mzk 0.1.0-alpha.2")?;
        if caps["version"] != v
            || ![
                "sample",
                "weighted",
                "direct",
                "conditional_play",
                "search",
                "player",
            ]
            .iter()
            .all(|s| {
                caps["features"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|x| x == *s))
            })
        {
            return Err("requires compatible mzk machine-v1 capabilities");
        }
        self.recovery.set(
            caps["features"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x == "jamendo_retry")),
        );
        self.machine.set(true);
        Ok(v.into())
    }
    pub fn check_sensitive(&self, q: &str) -> Result<()> {
        if [&self.cfg.key_env[..], "JAMENDO_CLIENT_ID", "OPENAI_API_KEY"]
            .iter()
            .any(|key| env::var(key).is_ok_and(|s| !s.is_empty() && q.contains(&s)))
        {
            return Err("sensitive tool input rejected");
        }
        Ok(())
    }
    async fn select(
        &self,
        name: &str,
        q: &str,
        mode: &str,
        recent: &mut Vec<Row>,
        input: &str,
    ) -> Result<Value> {
        if name == "search_music" {
            let v = self.rpc(json!({"op":"search","query":q,"limit":0})).await?;
            return Ok(json!({"count":v["total"].as_u64().ok_or("missing count")?}));
        }
        let mut req = json!({"op":"sample","query":q});
        let strategy = match name {
            "play_track" => {
                req["op"] = json!("direct");
                "direct"
            }
            "discover_music" => {
                self.diversify(&mut req, recent);
                if mode != "any" {
                    let a = recent
                        .last()
                        .map(|r| &r.artist_id)
                        .filter(|s| !s.is_empty())
                        .ok_or("previous artist unknown")?;
                    req[if mode == "same" { "only" } else { "without" }] = json!(a);
                }
                "exploration"
            }
            _ if q.is_empty() => "pure",
            _ => "guided",
        };
        // A sentence-final period is often copied into the title. Prefer a
        // literal hit. Only an explicit no_match permits a second read.
        let mut resolved = q;
        let v = match self.rpc(req).await {
            Err(NO_MATCH)
                if name == "play_track"
                    && !input.trim_start().starts_with("/play ")
                    && q.ends_with(['.', '。'])
                    && input.trim_end().ends_with(q)
                    && q.chars().count() > 1
                    && !input.contains(['《', '“', '"']) =>
            {
                resolved = q.strip_suffix(['.', '。']).ok_or(NO_MATCH)?;
                if resolved.trim().is_empty() || resolved.ends_with(['.', '。']) {
                    return Err(NO_MATCH);
                }
                self.rpc(json!({"op":"direct","query":resolved})).await?
            }
            other => other?,
        };
        self.finish(v, name, resolved, strategy, recent).await
    }
    fn diversify(&self, req: &mut Value, recent: &[Row]) {
        let window = &recent[recent.len().saturating_sub(self.policy.recent_window)..];
        req["avoid"] = json!(window.iter().map(|r| &r.id).collect::<Vec<_>>());
        if self.policy.artist_diversity {
            req["artists"] = json!(
                window
                    .iter()
                    .map(|r| &r.artist_id)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            );
        }
    }
    // machine-v1 rescans on every page. Bound both work and memory.
    // A partial page must never stand in for a full sampling population.
    async fn group(&self, term: &str) -> Result<Option<Value>> {
        let mut rows = Vec::new();
        let mut ids = std::collections::HashSet::new();
        let mut expected = None;
        loop {
            let offset = rows.len();
            let mut page = self
                .rpc(json!({"op":"search","query":term,"limit":256,"offset":offset}))
                .await?;
            let n = page["total"].as_u64().ok_or("missing count")?;
            if expected.is_some_and(|v| v != n) {
                return Err("catalog changed");
            }
            if n > trail::LIMIT as u64 {
                return Ok(None);
            }
            expected = Some(n);
            let Value::Array(items) = page["rows"].take() else {
                return Err("invalid catalog");
            };
            if (offset > 0 || page.get("offset").is_some()) && page["offset"] != offset
                || items.len() != (n as usize - offset).min(256)
            {
                return Err("incomplete catalog page");
            }
            for row in items {
                let id = row["id"].as_str().ok_or("invalid track")?;
                if !ids.insert(id.to_owned()) {
                    return Err("catalog changed");
                }
                rows.push(row);
            }
            if rows.len() == n as usize {
                page["rows"] = Value::Array(rows);
                page["offset"] = json!(0);
                return Ok(Some(page));
            }
        }
    }

    pub async fn vocabulary(&self) -> Result<Option<Vec<String>>> {
        let Some(page) = self.group("").await? else {
            return Ok(None);
        };
        let rows = page["rows"].as_array().ok_or("invalid catalog")?;
        let mut labels = Vec::new();
        for row in rows {
            let label = row["label"].as_str().ok_or("invalid catalog label")?;
            let album = row["album"].as_str().ok_or("invalid album")?;
            labels.push(format!("{label} {album}").to_lowercase());
        }
        Ok(Some(labels))
    }

    pub async fn drift(
        &self,
        terms: &[String],
        detour: Option<&[String]>,
        priority: usize,
        recent: &mut Vec<Row>,
    ) -> Result<Value> {
        for term in terms {
            self.check_sensitive(term)?;
        }
        if let Some(cues) = detour
            && !cues.is_empty()
            && let Some(mut page) = self.group("").await?
        {
            let reason = trail::away(&mut page, cues, recent, self.policy.recent_window)?;
            let (v, _) = trail::draw(&[page], recent, self.policy, 1, &mut rand::rng())?;
            let mut out = self
                .finish(v, "discover_music", "", "drift", recent)
                .await?;
            out["matched"] = json!("");
            out["sampler"] = json!("detour");
            out["basis"] = json!(reason);
            return Ok(out);
        }
        // No partial page may enter the lottery. Large groups retain mzk's
        // full-library reservoir, including its artist and recency policy.
        let mut pages = Vec::new();
        if terms.len() > 1 {
            for term in terms {
                let Some(page) = self.group(term).await? else {
                    break;
                };
                pages.push(page);
            }
            if pages.len() == terms.len() {
                let (v, index) =
                    trail::draw(&pages, recent, self.policy, priority, &mut rand::rng())?;
                let term = &terms[index];
                let mut out = self
                    .finish(v.clone(), "discover_music", term, "drift", recent)
                    .await?;
                out["matched"] = json!(term);
                out["union"] = v["union"].clone();
                out["sampler"] = json!("unique");
                return Ok(out);
            }
        }
        let mut fallback = None;
        let mut selected = None;
        for (i, term) in terms.iter().enumerate() {
            if pages.get(i).is_some_and(|p| p["total"] == 0) {
                continue;
            }
            let mut req = json!({"op":"sample","query":term});
            self.diversify(&mut req, recent);
            if detour.is_some()
                && let Some(row) = recent.last().filter(|r| !r.artist_id.is_empty())
            {
                req["without"] = json!(row.artist_id);
            }
            let mut sample = self.rpc(req.clone()).await;
            // After exhaustion, prefer any other eligible row to an immediate
            // repeat. This is a read before the only conditional play.
            if let Ok(v) = &sample
                && self.policy.recent_window > 0
                && v["relaxed"] == true
                && v["total"].as_u64().is_some_and(|n| n > 1)
                && let Some(last) = recent.last()
                && v["track"]["id"] == last.id
            {
                req["exclude"] = json!([last.id]);
                let mut alternate = self.rpc(req).await?;
                alternate["total"] = v["total"].clone();
                sample = Ok(alternate);
            }
            match sample {
                Err(NO_MATCH) => continue,
                Err(e) => return Err(e),
                Ok(v) if v["relaxed"] == true => {
                    fallback.get_or_insert((term, v));
                }
                Ok(v) => {
                    selected = Some((term, v));
                    break;
                }
            }
        }
        let (term, v) = selected.or(fallback).ok_or(NO_MATCH)?;
        let mut out = self
            .finish(v, "discover_music", term, "drift", recent)
            .await?;
        out["sampler"] = json!("reservoir");
        if terms.len() > 1 || detour.is_some_and(|c| !c.is_empty()) {
            out["basis"] = json!("large group, full-library sampler without cue comparison");
        }
        out["matched"] = json!(term);
        Ok(out)
    }
    async fn finish(
        &self,
        v: Value,
        name: &str,
        resolved: &str,
        strategy: &str,
        recent: &mut Vec<Row>,
    ) -> Result<Value> {
        let track = &v["track"];
        let field = |k: &str| {
            track[k]
                .as_str()
                .map(str::to_owned)
                .ok_or("invalid mzk row")
        };
        let row = Row {
            id: field("id")?,
            artist_id: field("artist_id")?,
            label: field("label")?,
            album: field("album")?,
        };
        if row.id.len() != 64
            || !row.id.bytes().all(|b| b.is_ascii_hexdigit())
            || row.label.is_empty()
            || row.label.contains(char::is_control)
        {
            return Err("invalid mzk selection");
        }
        let mut result = json!({"strategy":strategy,"total":v["total"].as_u64().ok_or("missing count")?,"relaxed":v["relaxed"]==true});
        if self.dry {
            result["planned"] = json!(name);
            result["query"] = json!(resolved);
            return Ok(result);
        }
        let played = self.rpc(json!({"op":"play","id":row.id})).await?;
        if played["confirmed"] != true || played["track"] != *track {
            return Err("track confirmation failed, check player");
        }
        result["playing"] = json!(row.label);
        recent.push(row);
        if recent.len() > 8 {
            recent.remove(0);
        }
        Ok(result)
    }
    async fn catalog(&self, q: &str) -> Result<Vec<Row>> {
        music::parse(&self.run(&query(vec!["local"], q)).await?)
    }
}
fn query<'a>(mut args: Vec<&'a str>, q: &'a str) -> Vec<&'a str> {
    if !q.is_empty() {
        args.extend(["--", q])
    }
    args
}
const SPEC: [(&str, &str, bool); 9] = [
    ("search_music", "Count local literal matches", true),
    (
        "play_track",
        "Play unique exact local title or Artist — Title",
        true,
    ),
    (
        "discover_music",
        "Explore local music with recent exclusions. Omit query unless a literal term was supplied",
        true,
    ),
    (
        "shuffle_music",
        "Native random local song, optional literal filter",
        true,
    ),
    ("get_player_status", "Read player state", false),
    ("pause_music", "Pause", false),
    ("resume_music", "Resume", false),
    ("stop_music", "Stop", false),
    (
        "jamendo_music",
        "Explicit online request only, fuzzy Jamendo playback",
        true,
    ),
];
pub trait Tools {
    fn schema(&self, known_artist: bool) -> Value;
    async fn call(
        &self,
        name: &str,
        args: Value,
        recent: &mut Vec<Row>,
        input: &str,
    ) -> Result<Value>;
}
impl Tools for Mzk<'_> {
    fn schema(&self, known_artist: bool) -> Value {
        Value::Array(SPEC.iter().filter(|(n,..)|*n!="jamendo_music"||self.online).map(|(name,desc,q)|{
 let props=if *name=="discover_music" && self.machine.get() && known_artist{json!({"query":{"type":"string","maxLength":256},"artist":{"type":"string","enum":["same","different","any"]}})}else if *q{json!({"query":{"type":"string","maxLength":256}})}else{json!({})};
 let required=if matches!(*name,"play_track"|"jamendo_music"|"search_music"){vec!["query"]}else{vec![]};
 json!({"type":"function","function":{"name":name,"description":desc,"parameters":{"type":"object","properties":props,"required":required,"additionalProperties":false}}})
 }).collect())
    }
    async fn call(
        &self,
        name: &str,
        args: Value,
        recent: &mut Vec<Row>,
        input: &str,
    ) -> Result<Value> {
        let (_, _, allows) = SPEC
            .iter()
            .find(|(n, ..)| *n == name && (*n != "jamendo_music" || self.online))
            .ok_or("unregistered tool")?;
        let obj = args.as_object().ok_or("expected object")?;
        let mode = match obj.get("artist") {
            None => "any",
            Some(v) if name == "discover_music" && self.machine.get() => v
                .as_str()
                .filter(|s| matches!(*s, "same" | "different" | "any"))
                .ok_or("invalid artist constraint")?,
            _ => return Err("unexpected tool parameter"),
        };
        if obj
            .keys()
            .any(|k| (k != "query" && k != "artist") || !*allows)
        {
            return Err("unexpected tool parameter");
        }
        let q = match obj.get("query") {
            Some(v) => v
                .as_str()
                .filter(|s| {
                    !s.trim().is_empty()
                        && !s.contains(char::is_control)
                        && s.chars().count() <= 256
                })
                .ok_or("invalid query")?,
            None if matches!(name, "play_track" | "jamendo_music" | "search_music") => {
                return Err("query required");
            }
            None => "",
        };
        self.check_sensitive(q)?;
        if self.machine.get()
            && matches!(
                name,
                "search_music" | "play_track" | "discover_music" | "shuffle_music"
            )
        {
            return self.select(name, q, mode, recent, input).await;
        }
        if name == "search_music" {
            return Ok(json!({"count":self.catalog(q).await?.len()}));
        }
        if self.dry && name != "get_player_status" {
            let checked = match name {
                "shuffle_music" | "discover_music" | "play_track" => {
                    let rows = self.catalog(q).await?;
                    music::choose(
                        &rows,
                        recent,
                        (name == "play_track").then_some(q),
                        &mut rand::rng(),
                    )?;
                    "local candidates"
                }
                "jamendo_music" => "authorization only",
                _ => {
                    let state = self.run(&["player", "status"]).await?;
                    match state.trim() {
                        "playing" | "paused" => (),
                        "stopped" if name == "stop_music" => (),
                        _ => return Err("player unavailable"),
                    };
                    "player state"
                }
            };
            return Ok(json!({"planned":name,"query":q,"checked":checked}));
        }
        let mut picked = None;
        let number;
        let argv = match name {
            "shuffle_music" => query(vec!["local", "--shuffle"], q),
            "play_track" | "discover_music" => {
                let rows = self.catalog(q).await?;
                let i = music::choose(
                    &rows,
                    recent,
                    (name == "play_track").then_some(q),
                    &mut rand::rng(),
                )?;
                if self.catalog(q).await? != rows {
                    return Err("library changed");
                }
                picked = Some(rows[i].clone());
                number = (i + 1).to_string();
                query(vec!["local", "--play", &number], q)
            }
            "jamendo_music" => vec!["p", "--", q],
            _ => {
                let action = match name {
                    "pause_music" => "pause",
                    "resume_music" => "resume",
                    "stop_music" => "stop",
                    _ => "status",
                };
                let state = if self.machine.get() {
                    self.rpc(json!({"op":"player","action":action})).await?["state"]
                        .as_str()
                        .ok_or("missing player state")?
                        .to_owned()
                } else {
                    self.run(&["player", action]).await?
                };
                let state = state.trim();
                if !matches!(
                    (action, state),
                    ("status", "paused" | "playing" | "stopped")
                        | ("pause", "paused")
                        | ("resume", "playing")
                        | ("stop", "stopped")
                ) {
                    return Err("unexpected player state");
                }
                return Ok(json!({"state":state}));
            }
        };
        let output = self.run(&argv).await?;
        let credit = output
            .trim_end()
            .strip_prefix("playing ")
            .filter(|s| !s.is_empty())
            .ok_or("playback unconfirmed")?;
        if let Some(row) = picked {
            if row.label != credit {
                return Err("unexpected track, check player");
            }
            recent.push(row);
            if recent.len() > 8 {
                recent.remove(0);
            }
        }
        Ok(json!({"playing":credit}))
    }
}

#[cfg(test)]
mod backoff_tests {
    use super::*;
    #[test]
    fn temporary_failures_and_limits_expire_without_replaying() {
        let b = Backoff::default();
        let now = tokio::time::Instant::now();
        for (err, seconds) in [
            ("metadata timed out", 5),
            ("metadata interrupted", 5),
            ("connection failed", 5),
            ("HTTP 503", 5),
            ("HTTP 429 (no retry)", 60),
            ("API error code 6 (no retry)", 60),
        ] {
            let msg = b.failure(format!("mzk: Jamendo {err} secret").as_bytes(), now);
            assert!(!msg.contains("secret"));
            assert!(b.check(now + Duration::from_secs(seconds - 1)).is_err());
            assert!(b.check(now + Duration::from_secs(seconds)).is_ok());
        }
        let b = Backoff::default();
        for err in [
            "mzk: no playable, licensed",
            "mzk: Jamendo HTTP 403 (no retry)",
            "unconfirmed",
        ] {
            b.failure(err.as_bytes(), now);
            assert!(b.check(now).is_ok());
        }
    }
}
