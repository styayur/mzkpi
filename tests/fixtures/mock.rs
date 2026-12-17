use std::env;
fn main() {
    assert!(env::var_os("OPENAI_API_KEY").is_none());
    let args: Vec<_> = env::args().skip(1).collect();
    if args[0] == "--version" {
        println!(
            "mzk {}",
            env::var("VERSION_TEST").unwrap_or("0.1.0-alpha.2".into())
        );
        return;
    }
    if args[0] == "machine-v1" && env::var("VERSION_TEST").as_deref() == Ok("future") {
        let req = &args[1];
        let track = r#"{"id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","artist_id":"","album":"","label":"春 — 月"}"#;
        if req.contains(r#""query":"月.""#) {
            let err = env::var("DIRECT_ERROR").unwrap();
            println!(r#"{{"api":1,"ok":false,"error":"{err}"}}"#);
            std::process::exit(1)
        }
        if req.contains(r#""query":"missing""#) && !req.contains("\"search\"") {
            println!(r#"{{"api":1,"ok":false,"error":"no_match"}}"#);
            std::process::exit(1)
        }
        let body = if req.contains("\"capabilities\"") {
            r#"{"version":"future","features":["sample","direct","search","conditional_play","weighted","player","jamendo_retry"]}"#.to_owned()
        } else if req.contains("\"search\"") {
            if req.contains(r#""query":"missing""#) {
                r#"{"rows":[],"total":0}"#.to_owned()
            } else {
                format!(r#"{{"rows":[{track}],"total":1}}"#)
            }
        } else if req.contains("\"play\"") {
            assert!(req.contains(&"a".repeat(64)));
            std::fs::File::create_new("effect").unwrap();
            if env::var_os("UNCONFIRMED").is_some() {
                println!(r#"{{"api":1,"ok":true,"result":{{"confirmed":false}}}}"#);
                return;
            }
            format!(r#"{{"confirmed":true,"track":{track}}}"#)
        } else {
            assert!(req.contains("\"sample\"") || req.contains("\"direct\""));
            format!(r#"{{"total":10000,"relaxed":false,"track":{track}}}"#)
        };
        println!(r#"{{"api":1,"ok":true,"result":{body}}}"#);
        return;
    }
    if args[0] == "player" {
        println!("{}", env::var("FIXTURE_STATE").unwrap_or("broken".into()));
        return;
    }
    if args[0] == "p" {
        if let Ok(marker) = env::var("JAMENDO_FAILURE") {
            assert_eq!(env::var("MZK_JAMENDO_RETRY").unwrap(), "1");
            std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open("attempt")
                .unwrap();
            if env::var_os("DELAY_FAILURE").is_some() {
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
            eprintln!("mzk: {marker} synthetic-secret");
        }
        std::process::exit(1)
    }
    if args.len() > 1 && ["--play", "--shuffle"].contains(&args[1].as_str()) {
        std::fs::write("effect", args.join("|")).unwrap();
        let label = if args[1] == "--play" {
            args.last().unwrap().as_str()
        } else {
            "月"
        };
        println!("playing 春 — {label}")
    } else {
        let term = if env::var_os("ECHO_TERM").is_some() {
            args.last().unwrap().as_str()
        } else {
            "月"
        };
        std::fs::write("searched", term).unwrap();
        println!("1\t春 — {term}\t")
    }
}
