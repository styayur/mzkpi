mod agent;
mod cooldown;
mod drift;
mod granite;
mod intent;
mod music;
mod provider;
mod tools;
mod trail;
use clap::{Parser, Subcommand};
use provider::Config;
use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead, IsTerminal},
};
use tools::{Mzk, Tools};
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Parser)]
#[command(
    version,
    about = "Music agent for mzk · enter a request or use --random"
)]
struct Cli {
    #[arg(short = 'p', long)]
    prompt: Option<String>,
    /// Native local shuffle without a model
    #[arg(long, conflicts_with = "prompt")]
    random: bool,
    #[arg(long, global = true)]
    json: bool,
    /// Plan changes without starting or controlling playback
    #[arg(long)]
    dry_run: bool,
    /// Allow Jamendo playback via mzk p
    #[arg(long)]
    online: bool,
    /// Built-in name, trusted Markdown or exploration JSON
    #[arg(long)]
    skill: Option<String>,
    #[command(subcommand)]
    command: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    Config,
    Doctor,
}
#[derive(serde::Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct Exploration {
    recent_window: usize,
    artist_diversity: bool,
}
impl Default for Exploration {
    fn default() -> Self {
        Self {
            recent_window: 8,
            artist_diversity: true,
        }
    }
}
fn exploration(value: Option<&str>) -> Result<Exploration> {
    let Some(path) = value.filter(|s| s.ends_with(".json")) else {
        return Ok(Exploration::default());
    };
    let bytes = std::fs::read(path).map_err(|_| "cannot read exploration skill")?;
    if bytes.len() > 8192 {
        return Err("skill too large");
    }
    let policy: Exploration =
        serde_json::from_slice(&bytes).map_err(|_| "invalid exploration skill")?;
    if policy.recent_window > 8 {
        return Err("recent_window must be 0–8");
    }
    Ok(policy)
}
fn strategy(value: Option<&str>) -> Result<String> {
    Ok(match value {
        None => "",
        Some("deep-focus") => include_str!("../skills/deep-focus.md"),
        Some("night-listening") => include_str!("../skills/night-listening.md"),
        Some(path) if path.ends_with(".json") => include_str!("../skills/music-exploration.md"),
        Some("music-exploration") => include_str!("../skills/music-exploration.md"),
        Some("pure-random") => include_str!("../skills/pure-random.md"),
        Some(path) if path.ends_with(".md") => {
            return std::fs::read_to_string(path)
                .ok()
                .filter(|s| s.len() <= 8192)
                .ok_or("invalid Markdown strategy");
        }
        _ => return Err("unknown skill"),
    }
    .into())
}
fn emit(v: Value, json_mode: bool) {
    if json_mode {
        println!("{}", json!({"ok":true,"result":v}))
    } else if let Some(s) = v["playing"].as_str() {
        println!("playing {s}");
        if let Some(reason) = v["route"].as_str() {
            println!("  {reason}  ·  /near   /drift   /far");
        }
    } else if let Some(nodes) = v["trail"].as_array() {
        println!("distance {} · /drift", v["distance"]);
        for (i, node) in nodes.iter().enumerate() {
            let mark = if v["current"] == i + 1 { "›" } else { " " };
            let terms = node
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" · ");
            println!("{mark} {}  {terms}", i + 1);
        }
        if v["current"].is_null() {
            println!("open library")
        }
    } else if let Some(s) = v.as_str() {
        println!("{s}")
    } else {
        println!("{v}")
    }
}
async fn run(cli: Cli) -> Result<()> {
    if cli.command.is_some()
        && (cli.prompt.is_some() || cli.random || cli.skill.is_some() || cli.dry_run)
    {
        return Err("unexpected options for subcommand");
    }
    let bypass = cli.random
        || matches!(
            cli.prompt.as_deref().map(str::trim),
            Some(
                "随机来一首"
                    | "回到完全随机"
                    | "/random"
                    | "随机播放"
                    | "随机播放一首"
                    | "shuffle"
                    | "play random music"
            )
        );
    let cfg = if bypass {
        Config::default()
    } else {
        Config::load()?
    };
    let t = Mzk {
        backoff: Default::default(),
        cfg: &cfg,
        machine: std::cell::Cell::new(false),
        recovery: std::cell::Cell::new(false),
        policy: if bypass {
            Exploration::default()
        } else {
            exploration(cli.skill.as_deref())?
        },
        dry: cli.dry_run,
        online: cli.online && env::var("JAMENDO_CLIENT_ID").is_ok_and(|s| !s.trim().is_empty()),
    };
    let show = |v| emit(v, cli.json);
    match cli.command {
        Some(Action::Config) => {
            show(json!(cfg));
            return Ok(());
        }
        Some(Action::Doctor) => {
            let mzk = t.probe().await?;
            let version = t.player_version().await?;
            let state = t
                .call("get_player_status", json!({}), &mut vec![], "")
                .await?;
            show(
                json!({"mzk":mzk,"mpv":version,"player":state["state"],"model_key_present":env::var_os(&cfg.key_env).is_some(),"jamendo":t.online,"jamendo_recovery_supported":t.recovery.get()}),
            );
            return Ok(());
        }
        None => (),
    }
    let skill = if bypass {
        String::new()
    } else {
        strategy(cli.skill.as_deref())?
    };
    let mut session = agent::Session::default();
    let (tx, mut lines) = tokio::sync::mpsc::channel(1);
    let interactive = cli.prompt.is_none() && !cli.random;
    if interactive && !io::stdin().is_terminal() {
        return Err("use -p or --random for non-interactive input");
    }
    if interactive {
        std::thread::spawn(move || {
            for line in io::stdin().lock().lines() {
                if tx.blocking_send(line).is_err() {
                    break;
                }
            }
        });
    }
    loop {
        let line = if interactive {
            if !cli.json {
                eprint!("mzkPi › ")
            }
            match lines.recv().await {
                None => return Ok(()),
                Some(v) => v.map_err(|_| "stdin error")?,
            }
        } else {
            cli.prompt.clone().unwrap_or_default()
        };
        let result = async {
            if interactive {
                match line.trim() {
                    "/exit" => return Ok(Value::Null),
                    "/help" => return Ok(json!("/drift [cue | cue] /distance 0..1 /trail [number|clear] /leave /back /associate scene /imagine scene /near /far /jamendo query /random /explore /wider /another /different /play title /search term /pause /resume /stop /preferences /help /model /status /clear /exit")),
                    "/model" => return Ok(json!(cfg.model)),
                    "/clear" => {
                        session = agent::Session::default();
                        return Ok(json!("cleared"));
                    }
                    _ => (),
                }
            }
            let trimmed = line.trim();
            let (cmd, arg) = trimmed.split_once(char::is_whitespace).unwrap_or((trimmed, ""));
            if matches!(cmd, "/trail" | "/leave" | "/back" | "/distance") {
                return session.trail.edit(cmd, arg.trim(), &mut session.cues, &mut session.filter);
            }
            t.probe().await?;
            if cli.random {
                // The standalone fast path has no history to maintain.
                if !cli.dry_run {
                    t.machine.set(false);
                }
                return t
                    .call("shuffle_music", json!({}), &mut session.recent, "")
                    .await;
            }
            if let Some(result) = session.journey(&t, &line).await { return result; }
            if let Some(result) = session.shortcut(&t, &line).await { return result; }
            t.check_sensitive(&line)?;
            session.turn(&cfg, &t, &line, &skill, cfg.max_rounds).await
        }
        .await;
        match result {
            Ok(Value::Null) => return Ok(()),
            Ok(v) => show(v),
            Err(e) if interactive => failure(e, cli.json),
            Err(e) => return Err(e),
        }
        if !interactive {
            return Ok(());
        }
    }
}
fn failure(e: &str, j: bool) {
    if j {
        let mut item = json!({"ok":false,"error":e});
        if e == "interrupted" {
            item["source"] = json!("cancelled")
        }
        println!("{item}")
    } else {
        eprintln!("mzkpi: {e}")
    }
}
async fn interrupt() {
    #[cfg(windows)]
    if let Ok(mut events) = tokio::signal::windows::ctrl_break() {
        tokio::select! {_=events.recv()=>(),_=tokio::signal::ctrl_c()=>()}
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) if e.use_stderr() && env::args_os().any(|s| s == "--json") => {
            failure("invalid arguments", true);
            std::process::exit(2)
        }
        Err(e) => e.exit(),
    };
    let j = cli.json;
    let r = tokio::select! {r=run(cli)=>r,_=interrupt()=>Err("interrupted")};
    if let Err(e) = r {
        failure(e, j);
        std::process::exit(if e == "interrupted" { 130 } else { 1 })
    }
}
