use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::Command,
    sync::OnceLock,
    thread,
    time::Duration,
};
fn fixture() -> (tempfile::TempDir, Command) {
    static BIN: OnceLock<tempfile::TempDir> = OnceLock::new();
    let name = format!("模拟 mzk{}", std::env::consts::EXE_SUFFIX);
    let bin = BIN.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            Command::new("rustc")
                .args(["tests/fixtures/mock.rs", "-o"])
                .arg(dir.path().join(&name))
                .status()
                .unwrap()
                .success()
        );
        dir
    });
    let d = tempfile::tempdir().unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_mzkpi"));
    c.current_dir(d.path())
        .arg("--json")
        .env_remove("MZKPI_CONFIG")
        .env("LOCALAPPDATA", d.path())
        .env("XDG_STATE_HOME", d.path())
        .env("MZKPI_MZK", bin.path().join(name))
        .env("MZK_MPV", "missing")
        .env("OPENAI_API_KEY", "synthetic-secret");
    (d, c)
}
fn run(c: &mut Command, code: i32) -> Value {
    let out = c.output().unwrap();
    assert_eq!(out.status.code(), Some(code));
    assert!(out.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("synthetic-secret"));
    serde_json::from_slice(&out.stdout).unwrap()
}
fn call(name: &str, args: Value) -> Value {
    json!({"choices":[{"finish_reason":"tool_calls","message":{"role":"assistant","content":null,"tool_calls":[{"type":"function","id":"abc","function":{"name":name,"arguments":args.to_string()}}]}}]})
}
fn server(replies: Vec<Value>) -> (tempfile::TempDir, Command, thread::JoinHandle<()>) {
    server_for("听月", replies)
}
fn server_for(
    prompt: &str,
    replies: Vec<Value>,
) -> (tempfile::TempDir, Command, thread::JoinHandle<()>) {
    let (d, mut c) = fixture();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    fs::write(d.path().join("配置.json"),json!({"base_url":format!("http://{}/v1",l.local_addr().unwrap()),"key_env":"OPENAI_API_KEY","timeout_secs":1,"max_rounds":replies.len()}).to_string()).unwrap();
    c.env("MZKPI_CONFIG", "配置.json").args(["-p", prompt]);
    let h = thread::spawn(move || {
        for (i, r) in replies.into_iter().enumerate() {
            let (mut stream, _) = l.accept().unwrap();
            let mut read = BufReader::new(&stream);
            let mut head = String::new();
            while !head.ends_with("\r\n\r\n") {
                assert!(read.read_line(&mut head).unwrap() > 0)
            }
            assert!(head.starts_with("POST /v1/chat/completions "));
            assert!(
                head.to_lowercase()
                    .contains("authorization: bearer synthetic-secret")
            );
            let size = head
                .to_lowercase()
                .lines()
                .find_map(|s| {
                    s.strip_prefix("content-length: ")
                        .map(|s| s.parse().unwrap())
                })
                .unwrap();
            let mut buf = vec![0; size];
            read.read_exact(&mut buf).unwrap();
            let v: Value = serde_json::from_slice(&buf).unwrap();
            assert!(v["tools"].is_array());
            if i > 0 {
                assert_eq!(v["messages"][3]["tool_call_id"], "abc");
                assert!(!v.to_string().contains("春"))
            }
            if r.is_null() {
                thread::sleep(Duration::from_millis(1300));
                return;
            }
            let body = r.to_string();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            )
            .unwrap();
        }
    });
    (d, c, h)
}
#[test]
fn protocol() {
    let (d, mut c, h) = server(vec![
        call("search_music", json!({"query":"月"})),
        call("play_track", json!({"query":"月"})),
    ]);
    assert_eq!(
        run(&mut c, 0),
        json!({"ok":true,"result":{"playing":"春 — 月"}})
    );
    assert_eq!(
        fs::read_to_string(d.path().join("effect")).unwrap(),
        "local|--play|1|--|月"
    );
    h.join().unwrap();
}
#[test]
fn dry_run() {
    let (d, mut c, h) = server_for(
        "Shuffle jazz",
        vec![call("shuffle_music", json!({"query":"jazz"}))],
    );
    assert_eq!(
        run(c.arg("--dry-run"), 0)["result"]["planned"],
        "shuffle_music"
    );
    assert!(!d.path().join("effect").exists());
    h.join().unwrap();
}
#[test]
fn errors() {
    for (r, e) in [
        (
            call("shuffle_music", json!({"query":"synthetic-secret"})),
            "unexpected tool",
        ),
        (call("shell", json!({})), "unregistered"),
        (call("pause_music", json!({"query":"x"})), "unexpected tool"),
        (call("get_player_status", json!({})), "unexpected tool"),
        (call("search_music", json!({"query":"月"})), "round limit"),
        (call("jamendo_music", json!({"query":"test"})), "Jamendo"),
        (json!({"error":"synthetic-secret"}), "invalid"),
        (Value::Null, "timeout"),
    ] {
        let (_d, mut c, h) = server(vec![r]);
        let v = run(c.arg("--online").env("JAMENDO_CLIENT_ID", "fixture"), 1);
        assert!(v["error"].as_str().unwrap().contains(e), "{v}");
        h.join().unwrap();
    }
}
#[test]
fn cli() {
    for (k, v, arg, code, e) in [
        ("MZKPI_MZK", "missing", "--random", 1, "mzk missing"),
        ("VERSION_TEST", "old", "--random", 1, "requires"),
        ("x", "", "doctor", 1, "mpv missing"),
        ("x", "", "--oops", 2, "arguments"),
        ("MZKPI_CONFIG", "bad", "config", 1, "invalid"),
    ] {
        let (d, mut c) = fixture();
        fs::write(d.path().join("bad"), r#"{"max_rounds":0}"#).unwrap();
        assert!(
            run(c.env(k, v).arg(arg), code)["error"]
                .as_str()
                .unwrap()
                .contains(e)
        )
    }
}
#[cfg(unix)]
#[test]
fn interrupt() {
    let (_d, mut c, h) = server(vec![Value::Null]);
    let mut child = c.stdout(std::process::Stdio::piped()).spawn().unwrap();
    thread::sleep(Duration::from_millis(400));
    assert!(
        Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(child.wait().unwrap().code(), Some(130));
    h.join().unwrap();
}

#[test]
fn isolated_random() {
    for path in ["missing", "broken"] {
        let (d, mut c) = fixture();
        fs::write(d.path().join("broken"), "{").unwrap();
        run(c.env("MZKPI_CONFIG", path).arg("--random"), 0);
        assert_eq!(
            fs::read_to_string(d.path().join("effect")).unwrap(),
            "local|--shuffle"
        );
    }
}
#[test]
fn reject_batch_before_play() {
    let mut r = call("shuffle_music", json!({}));
    let a = r["choices"][0]["message"]["tool_calls"]
        .as_array_mut()
        .unwrap();
    a.push(a[0].clone());
    let (d, mut c, h) = server(vec![r]);
    run(&mut c, 1);
    h.join().unwrap();
    assert!(!d.path().join("effect").exists());
}
#[test]
fn dry_direct_requires_hit() {
    let (d, mut c, h) = server_for(
        "play absent",
        vec![call("play_track", json!({"query":"absent"}))],
    );
    run(c.arg("--dry-run"), 1);
    h.join().unwrap();
    assert!(!d.path().join("effect").exists());
}

#[test]
fn machine_exploration() {
    for dry in [true, false] {
        let (d, mut c) = fixture();
        c.env("VERSION_TEST", "future")
            .env_remove("OPENAI_API_KEY")
            .args(["--skill", "music-exploration", "-p", "帮我探索新的音乐"]);
        if dry {
            c.arg("--dry-run");
        }
        let v = run(&mut c, 0);
        assert_eq!(v["result"]["strategy"], "exploration");
        assert_eq!(v["result"]["total"], 10000);
        assert_eq!(d.path().join("effect").exists(), !dry);
    }
}
#[test]
fn empty_response_and_object_arguments() {
    let (d, mut c, h) = server(vec![
        json!({"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":""}}]}),
    ]);
    run(&mut c, 1);
    h.join().unwrap();
    assert!(!d.path().join("effect").exists());
    let mut r = call("play_track", json!({}));
    r["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"] = json!({"query":"月"});
    let (_d, mut c, h) = server(vec![r]);
    assert_eq!(
        run(c.env("VERSION_TEST", "future"), 0)["result"]["strategy"],
        "direct"
    );
    h.join().unwrap();
}

#[test]
fn exploration_settings_are_data_only() {
    for (settings, code) in [
        (json!({"recent_window":4,"artist_diversity":false}), 0),
        (json!({"recent_window":9,"artist_diversity":true}), 1),
        (
            json!({"recent_window":4,"artist_diversity":true,"shell":"never"}),
            1,
        ),
    ] {
        let (d, mut c) = fixture();
        fs::write(d.path().join("skill.json"), settings.to_string()).unwrap();
        run(
            c.env("VERSION_TEST", "future").args([
                "--skill",
                "skill.json",
                "--dry-run",
                "-p",
                "/explore",
            ]),
            code,
        );
        assert!(!d.path().join("effect").exists());
    }
}

#[test]
fn jamendo_delegates_retry_once_and_redacts_errors() {
    for (error, reason) in [
        ("Jamendo HTTP 429 (no retry)", "rate limited"),
        ("Jamendo metadata timed out", "metadata"),
        ("mpv loading confirmation timed out", "unconfirmed"),
        ("Jamendo HTTP 403 (no retry)", "rejected"),
    ] {
        let (d, mut c, h) = server_for(
            "Play on Jamendo piano",
            vec![call("jamendo_music", json!({"query":"piano"}))],
        );
        let v = run(
            c.env("VERSION_TEST", "future")
                .env("JAMENDO_CLIENT_ID", "fixture")
                .env("JAMENDO_FAILURE", error)
                .arg("--online"),
            1,
        );
        assert!(v["error"].as_str().unwrap().contains(reason), "{v}");
        assert!(d.path().join("attempt").exists());
        h.join().unwrap();
    }
}
#[test]
fn local_structured_calls_without_ids() {
    let r = json!({"choices":[{"finish_reason":"stop","message":{"role":"assistant","tool_calls":[{"function":{"name":"play_track","arguments":{"query":"月"}}}]}}]});
    let (_d, mut c, h) = server(vec![r]);
    assert_eq!(
        run(c.arg("--dry-run"), 0)["result"]["planned"],
        "play_track"
    );
    h.join().unwrap();
}

#[test]
fn explicit_sampler_keeps_the_filter_and_rejects_other_effects() {
    for (prompt, tool, want) in [
        ("Explore jazz", "discover_music", "exploration"),
        ("Shuffle jazz", "shuffle_music", "guided"),
    ] {
        let (d, mut c, h) = server_for(prompt, vec![call(tool, json!({"query":"jazz"}))]);
        let result = run(c.env("VERSION_TEST", "future").arg("--dry-run"), 0);
        assert_eq!(result["result"]["strategy"], want);
        assert_eq!(result["result"]["query"], "jazz");
        h.join().unwrap();
        assert!(!d.path().join("effect").exists());
    }
    for (prompt, tool) in [
        ("Explore jazz", "shuffle_music"),
        ("Shuffle jazz", "discover_music"),
        ("听月", "shuffle_music"),
    ] {
        let (d, mut c, h) = server_for(
            prompt,
            vec![call(
                tool,
                if prompt == "听月" {
                    json!({})
                } else {
                    json!({"query":"jazz"})
                },
            )],
        );
        run(&mut c, 1);
        h.join().unwrap();
        assert!(!d.path().join("effect").exists());
    }
    for prompt in [
        "播放一些爵士乐",
        "What is the current playback status?",
        "搜索月",
        "Explore jazz",
    ] {
        let (d, mut c, h) = server_for(prompt, vec![call("play_track", json!({"query":"月"}))]);
        run(c.env("VERSION_TEST", "future"), 1);
        h.join().unwrap();
        assert!(!d.path().join("effect").exists());
    }
}

#[test]
fn title_punctuation_is_only_relaxed_after_a_miss_on_unquoted_text() {
    for (prompt, err, ok) in [
        ("Play the song titled 月.", "no_match", true),
        ("播放《月.》", "no_match", false),
        ("Play the song titled 月.", "ambiguous", false),
    ] {
        let (d, mut c, h) = server_for(prompt, vec![call("play_track", json!({"query":"月."}))]);
        let result = run(
            c.env("VERSION_TEST", "future")
                .env("DIRECT_ERROR", err)
                .arg("--dry-run"),
            if ok { 0 } else { 1 },
        );
        if ok {
            assert_eq!(result["result"]["query"], "月");
        }
        h.join().unwrap();
        assert!(!d.path().join("effect").exists());
    }
}

#[test]
fn pending_jamendo_survives_abrupt_exit_and_degrades_without_storage() {
    let state = tempfile::tempdir().unwrap();
    let start = |root: &std::path::Path| {
        let (d, mut c, h) = server_for(
            "Play on Jamendo folk",
            vec![call("jamendo_music", json!({"query":"folk"}))],
        );
        c.env("LOCALAPPDATA", root)
            .env("XDG_STATE_HOME", root)
            .env("VERSION_TEST", "future")
            .env("JAMENDO_CLIENT_ID", "fixture")
            .env("JAMENDO_FAILURE", "Jamendo metadata timed out")
            .arg("--online");
        (d, c, h)
    };
    let (owner, mut cmd, h) = start(state.path());
    let mut process = cmd.env("DELAY_FAILURE", "1").spawn().unwrap();
    for _ in 0..200 {
        if owner.path().join("attempt").is_file() {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    let started = owner.path().join("attempt").is_file();
    process.kill().unwrap();
    process.wait().unwrap();
    h.join().unwrap();
    assert!(started);
    let (d, mut retry, h) = start(state.path());
    assert!(
        run(&mut retry, 1)["error"]
            .as_str()
            .unwrap()
            .contains("cooling down")
    );
    h.join().unwrap();
    assert!(!d.path().join("attempt").exists());
    let blocked = state.path().join("file");
    fs::write(&blocked, "keep").unwrap();
    let (d, mut fallback, h) = start(&blocked);
    assert!(
        run(&mut fallback, 1)["error"]
            .as_str()
            .unwrap()
            .contains("metadata timeout")
    );
    h.join().unwrap();
    assert!(d.path().join("attempt").is_file());
    assert_eq!(fs::read_to_string(blocked).unwrap(), "keep");
}
#[test]
fn cooldown_crosses_processes_but_not_profiles() {
    let state = tempfile::tempdir().unwrap();
    for i in 0..3 {
        let (d, mut c, h) = server_for(
            "Play on Jamendo piano",
            vec![call("jamendo_music", json!({"query":"piano"}))],
        );
        if i != 2 {
            c.env("LOCALAPPDATA", state.path())
                .env("XDG_STATE_HOME", state.path());
        }
        let v = run(
            c.env("VERSION_TEST", "future")
                .env("JAMENDO_CLIENT_ID", "fixture")
                .env("JAMENDO_FAILURE", "Jamendo HTTP 429 (no retry)")
                .arg("--online"),
            1,
        );
        h.join().unwrap();
        assert_eq!(d.path().join("attempt").exists(), i != 1);
        assert_eq!(
            v["error"].as_str().unwrap().contains("cooling down"),
            i == 1
        );
    }
    let data = fs::read_to_string(state.path().join("mzkpi/jamendo.until")).unwrap();
    assert!(data.parse::<u128>().is_ok());
    let (d, mut c) = fixture();
    run(
        c.env("LOCALAPPDATA", state.path())
            .env("XDG_STATE_HOME", state.path())
            .arg("--random"),
        0,
    );
    assert!(d.path().join("effect").exists());
}

#[test]
fn granite_array_is_opt_in_and_scoped() {
    let content = r#"[{"name":"play_track","arguments":{"query":"月"}}]"#;
    for (enabled, prompt, ok) in [
        (false, "播放《月》", false),
        (true, "播放《月》", true),
        (true, "播放《风》", false),
        (true, "播放一些爵士乐", false),
    ] {
        let response = json!({"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":content}}]});
        let (d, mut c, h) = server_for(prompt, vec![response]);
        let path = d.path().join("配置.json");
        let mut cfg: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        cfg["granite_tools"] = json!(enabled);
        fs::write(path, cfg.to_string()).unwrap();
        run(&mut c, if ok { 0 } else { 1 });
        h.join().unwrap();
        assert_eq!(d.path().join("effect").exists(), ok);
    }
}

#[test]
fn alternating_targets_and_equal_size_searches_are_bound_to_the_turn() {
    for (prompt, target, stale, tool) in [
        ("播放《山川》", "山川", "山", "play_track"),
        ("Play “Blue Sky”", "Blue Sky", "Sky", "play_track"),
        ("播放《山》", "山", "山川", "play_track"),
        ("Play \"Sky\"", "Sky", "Blue Sky", "play_track"),
        ("搜索山川", "山川", "山", "search_music"),
        ("Search for Blue Sky", "Blue Sky", "Sky", "search_music"),
        ("查找山", "山", "山川", "search_music"),
        ("Search for Sky", "Sky", "Blue Sky", "search_music"),
    ] {
        for (term, valid) in [(target, true), (stale, false)] {
            let (d, mut c, h) = server_for(prompt, vec![call(tool, json!({"query":term}))]);
            let out = run(c.env("ECHO_TERM", "1"), if valid { 0 } else { 1 });
            h.join().unwrap();
            if tool == "search_music" {
                if valid {
                    assert_eq!(out["result"]["count"], 1);
                    assert_eq!(
                        fs::read_to_string(d.path().join("searched")).unwrap(),
                        target
                    );
                } else {
                    assert!(!d.path().join("searched").exists());
                }
            }
            assert_eq!(
                d.path().join("effect").exists(),
                valid && tool == "play_track"
            );
        }
    }
}

#[test]
fn local_drift_and_word_suggestions_cannot_dispatch_other_tools() {
    let (d, mut c) = fixture();
    let v = run(
        c.env("VERSION_TEST", "future")
            .args(["--dry-run", "-p", "/drift 紧张"]),
        0,
    );
    assert_eq!(
        v["result"]["cues"],
        json!(["悬疑", "suspense", "frantic", "battle"])
    );
    assert!(!d.path().join("effect").exists());
    let (d, mut c, h) = server_for(
        "/imagine dusk",
        vec![call("suggest_words", json!({"query":"night|月"}))],
    );
    let v = run(c.env("VERSION_TEST", "future"), 0);
    h.join().unwrap();
    assert_eq!(v["result"]["cues"], json!(["night", "月"]));
    assert!(d.path().join("effect").exists());
    for reply in [
        call("stop_music", json!({})),
        call("suggest_words", json!({"query":"night","id":"x"})),
        call("suggest_words", json!({"query":"night|synthetic-secret"})),
    ] {
        let (d, mut c, h) = server_for("/imagine dusk", vec![reply]);
        run(c.env("VERSION_TEST", "future"), 1);
        h.join().unwrap();
        assert!(!d.path().join("effect").exists());
    }
}
#[test]
fn invalid_or_unauthorized_routes_fail_closed() {
    for prompt in [
        "/near",
        "/far song",
        "/drift a||b",
        "/drift a|b|c|d|e",
        "/jamendo moon",
    ] {
        let (d, mut c) = fixture();
        run(c.env("VERSION_TEST", "future").args(["-p", prompt]), 1);
        assert!(!d.path().join("effect").exists());
    }
}

#[test]
fn imagination_fallback_is_explicit_and_never_replays() {
    let malformed = json!({"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"bad"}}]});
    for (reply, enabled, source) in [
        (malformed.clone(), false, None),
        (malformed, true, Some("local_protocol_fallback")),
        (
            call("suggest_words", json!({"query":"missing"})),
            false,
            Some("local_after_ai"),
        ),
        (
            call("suggest_words", json!({"query":"night"})),
            true,
            Some("ai"),
        ),
        (call("play_track", json!({"query":"night"})), true, None),
    ] {
        let (d, mut c, h) = server_for("/imagine dusk | moon", vec![reply]);
        let path = d.path().join("配置.json");
        let mut cfg: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        cfg["imagine_fallback"] = json!(enabled);
        fs::write(path, cfg.to_string()).unwrap();
        let v = run(c.env("VERSION_TEST", "future"), i32::from(source.is_none()));
        h.join().unwrap();
        assert_eq!(v["result"]["source"].as_str(), source);
        assert_eq!(d.path().join("effect").exists(), source.is_some());
    }
    let (d, mut c, h) = server_for(
        "/imagine dusk | moon",
        vec![call("suggest_words", json!({"query":"night"}))],
    );
    let v = run(c.env("VERSION_TEST", "future").env("UNCONFIRMED", "1"), 1);
    h.join().unwrap();
    assert_eq!(v["error"], "track confirmation failed, check player");
    assert!(d.path().join("effect").exists());
}

#[test]
fn trail_edits_do_not_start_playback_and_empty_near_fails() {
    for (command, code) in [
        ("/distance 0.7", 0),
        ("/distance NaN", 1),
        ("/trail", 0),
        ("/back", 1),
        ("/leave", 0),
        ("/near", 1),
        ("/trail clear", 0),
        ("/associate", 1),
    ] {
        let (d, mut c) = fixture();
        run(c.env("VERSION_TEST", "future").args(["-p", command]), code);
        assert!(!d.path().join("effect").exists());
    }
}

#[test]
fn clarify_before_dispatch_and_block_secret_echo() {
    for prompt in [
        "在线播放雨或雪",
        "播放雨和雪",
        "Play Moon tomorrow",
        "Shuffle jazz unless busy",
        "play synthetic-secret",
        "/imagine synthetic-secret",
    ] {
        let (d, mut c) = fixture();
        let r = run(
            c.env("VERSION_TEST", "future")
                .env("JAMENDO_CLIENT_ID", "fixture")
                .args(["--online", "-p", prompt]),
            1,
        );
        let error = r["error"].as_str().unwrap();
        assert!(
            error.contains("/search") || error.contains("sensitive"),
            "{r}"
        );
        assert!(!d.path().join("effect").exists() && !d.path().join("attempt").exists());
    }
}

#[test]
fn local_edits_and_random_are_independent() {
    let (_d, mut c) = fixture();
    assert_eq!(
        run(
            c.env("MZKPI_MZK", "missing").args(["-p", "/distance 0.3"]),
            0
        )["result"]["distance"],
        0.3
    );
    for q in [" /random ", "shuffle", "随机播放一首"] {
        let (d, mut c) = fixture();
        run(
            c.env("MZKPI_CONFIG", "missing")
                .args(["--skill", "missing.json", "-p", q]),
            0,
        );
        assert_eq!(
            fs::read_to_string(d.path().join("effect")).unwrap(),
            "local|--shuffle"
        );
    }
}
