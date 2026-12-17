# Discovery 0.2.2

The opt-in provider harness in tests/live_model.py accepts --live, --live-session or --live-long followed by absolute paths to mzkPi and mzk. The long run uses one terminal for 16 bilingual requests including title changes, status, search counts, literal shuffle and exploration. It checks returned terms and candidate counts, flags unexpected direct plans and excludes local status fallback. It uses empty labeled files and never proves audible sound. Provider calls may cost money. Granite results include explicit function selection and strict array adaptation. See release notes for live results.

Separate CI tests simulate rate limits across processes, check exclusive locks and expiry, isolate profiles, and reject malformed, duplicate, unscoped and unsolicited Granite calls. Real service and audio checks run separately.

# Discovery 0.2.1

Run python tests/live_model.py --live-session PATH_TO_MZKPI PATH_TO_MZK with an explicitly configured tool-capable provider. It uses one isolated terminal for a named title, two different filters and a status question. Compare with --live for seven independent prompts. Each may incur provider costs. Local status fallback is excluded from provider hits. Both use synthetic labels and dry runs. See release notes for actual observations. CI separately injects stale structured calls and simulates network errors and cooldown expiry.

真实模型多轮测试全程预演。播放证据与模型策略命中率分开记录，模拟故障不计为真实网络验收。

# Discovery 0.2.0

Ubuntu 24.04 under WSL2 ran the native Linux mzk and mzkPi preview archives and Linux mpv v0.42.0 with PulseAudio forwarded through WSLg. Closing a private pseudo-terminal after the launcher exited left playback active. Stereo PCM, 22,050 Hz, zero position change over three seconds paused, 2.99 seconds of progress over three seconds resumed, replacement and EOF were observed. The listener confirmed audio, pause, resume and replacement. This covers the WSLg output route. Bare-metal ALSA devices were not exercised.

Live model tests are opt-in and outside CI. Configure a trusted tool-capable provider and run python tests/live_model.py --live PATH_TO_MZKPI PATH_TO_MZK. Seven synthetic prompts cover two named plays, three guided filters, exploration and status. These dry runs use empty labeled files and cannot establish audio facts. The harness reports misses and does not save responses. A model emitting only prose or text-shaped function calls is unsupported. See release notes for tested combinations.

Synthetic fault tests in mzk exercise 503 recovery, delayed metadata, exhausted retries, invalid data, rate limits and Retry-After. mzkPi checks credential redaction, capability gating and single invocation. Live tests use a registered client ID separately. Slow handshakes during concurrent downloads exhausted the initial two-second connection deadline twice. Only the recovery connection gets the extended window. Neither this policy nor the model can guarantee a working audio CDN.

Linux 真实听音覆盖 WSL2、Ubuntu 用户空间、PulseAudio 与 Windows 扬声器。模型测试和模拟网络故障各自独立，不能替代听感验收。

# Discovery acceptance matrix

Run python tests/joint.py with paths to extracted mzkpi and mzk binaries. It uses an isolated synthetic library without audio or network access.

| Scope | Evidence and limit |
|---|---|
| Native builds | Rust fmt, Clippy, workspace tests, release packaging and extracted CLI on Windows and Linux. Check exact release CI before use. |
| Offline | Fixture checks missing and broken config, dry-run effects, direct ambiguity and duplicate changes. Synthetic future-version adapter exercises negotiated selection. |
| Catalog | mzk tests cover Unicode, page reordering, stale IDs, strict exclusion and exhaustion. Fixed seed, 1,000 draws per size, ten bins and chi-square below 40 at 10/100/1,000/10,000. Artist discount uses 10,000 draws. |
| Errors | Loopback timeouts and invalid responses are simulations. Unix SIGINT runs in CI. The public package workflow also sends Ctrl+C in an isolated Windows console. |
| Windows hardware | Resonance CI binary with Alpha 3 candidate eaf1fda and official mpv v0.42.0 played two real Unicode WAV files. Separate console process exited before status, pause, dry-run while paused, resume, two replacements, stop and EOF. Observed decoded stereo, WASAPI and advancing position. A listener confirmed pause, resume and replacement on a separate direct mpv replay. Ctrl+C during loopback HTTP exited 130. |
| Real AI and streaming | Local Qwen3 0.6B Q8 via llama.cpp b13363 selected a unique title with Resonance and separately started authorized Jamendo playback. A free exploration prompt returned no matches, motivating deterministic shortcuts. Live API pages differed, weekly and genre queries returned tracks. Earlier network failures remain relevant. No live credentials in CI. |
| Timing | Candidate eaf1fda, Windows MSVC, one synthetic sorted directory with empty WAV entries. Wall time for sample including launch, seed 42, was 21.0, 21.1, 35.7 and 175.7 ms respectively. These single observations do not measure playback latency. |

The preview deferred broader model and Linux audio checks to Discovery. Release notes distinguish candidate observations from published-package rechecks. Checksums do not establish signatures or reproducibility.

# Resonance verification

Windows GNU, isolated Unicode folder, two Windows WAV files. Published mzk Alpha 2 passed local dry-run but rejected official mpv v0.42.0 during its version check. Test Alpha 3 separately. Loopback model responses and fixture executables exercise protocol only. For speaker acceptance play a known recording, close the launching terminal, listen for continuity, pause and resume from a second terminal, replace the song and let it end. Record audibility separately from IPC confirmation.

# Verification · Genesis Preview

Windows GNU x86-64, PowerShell 7.7. Isolated real mzk release probe details in [compatibility](MZK_COMPATIBILITY.md). Native shuffle through mzkPi reached a missing player error. The initial CLI test exposed a global JSON flag conflict with subcommands. The corrected suite retains that case.

Reproduce with cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace and cargo build --release --locked. CI runs on Windows MSVC and Linux GNU. Tests use seeded synthetic rows, a loopback Chat Completions server and a separate fixture executable. Linux also sends SIGINT. See the release for exact CI evidence. package.py checks extracted files and runs help, version and JSON config. Manual workflow dispatch on the release tag downloads and verifies public assets.

Unverified separately: real model authentication and tool behavior, live Jamendo, real mpv, audible playback and terminal-close survival. For acceptance use a trusted library and mpv, test --random, confirm sound after closing the terminal, request pause and resume via a configured model, then test an explicitly online request with a registered ID. Record redacted outcomes separately.
