use crate::*;
use music::Row;
use std::{path::PathBuf, process::Stdio, time::Duration};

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
    pub online: bool,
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
        let mut cmd = tokio::process::Command::new(
            executable("MZKPI_MZK", "mzk").ok_or("mzk missing or path invalid")?,
        );
        if !self.cfg.key_env.is_empty() {
            cmd.env_remove(&self.cfg.key_env);
        }
        if args[0] != "p" {
            cmd.env_remove("JAMENDO_CLIENT_ID");
        }
        cmd.env_remove("OPENAI_API_KEY")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .args(args);
        let out = tokio::time::timeout(Duration::from_secs(35), cmd.output())
            .await
            .map_err(|_| "mzk timeout, check player status")?
            .map_err(|_| "cannot start mzk")?;
        if !out.status.success() {
            return Err(match args[0] {
                "player" => "player operation failed",
                "p" => "Jamendo or playback unavailable",
                "local" => "check library and mpv >= 0.40",
                _ => "mzk command failed",
            });
        }
        String::from_utf8(out.stdout).map_err(|_| "invalid mzk output")
    }
    pub async fn probe(&self) -> Result<String> {
        let version = self.run(&["--version"]).await?;
        match version.trim() {
            "mzk 0.1.0-alpha.2" | "mzk 0.1.0-alpha.3" => Ok(version.trim()[4..].into()),
            _ => Err("requires mzk 0.1.0-alpha.2 or 0.1.0-alpha.3"),
        }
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
    (
        "search_music",
        "Count local literal matches on page one",
        true,
    ),
    (
        "play_track",
        "Play unique exact local title or Artist — Title",
        true,
    ),
    (
        "discover_music",
        "Explore local first page with artist diversity and recent exclusions",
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
    fn schema(&self) -> Value;
    async fn call(&self, name: &str, args: Value, recent: &mut Vec<Row>) -> Result<Value>;
}
impl Tools for Mzk<'_> {
    fn schema(&self) -> Value {
        Value::Array(SPEC.iter().filter(|(n,..)|*n!="jamendo_music"||self.online).map(|(name,desc,q)|{
 let props=if *q{json!({"query":{"type":"string","maxLength":256}})}else{json!({})};
 let required=if matches!(*name,"play_track"|"jamendo_music"|"search_music"){vec!["query"]}else{vec![]};
 json!({"type":"function","function":{"name":name,"description":desc,"parameters":{"type":"object","properties":props,"required":required,"additionalProperties":false}}})
 }).collect())
    }
    async fn call(&self, name: &str, args: Value, recent: &mut Vec<Row>) -> Result<Value> {
        let (_, _, allows) = SPEC
            .iter()
            .find(|(n, ..)| *n == name && (*n != "jamendo_music" || self.online))
            .ok_or("unregistered tool")?;
        let obj = args.as_object().ok_or("expected object")?;
        if obj.keys().any(|k| k != "query" || !*allows) {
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
        if env::var(&self.cfg.key_env).is_ok_and(|s| !s.is_empty() && q.contains(&s)) {
            return Err("sensitive tool input rejected");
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
                let state = self.run(&["player", action]).await?;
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
