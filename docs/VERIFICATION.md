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

Stable remains gated on broader model compatibility, longer listening sessions and real Linux audio. Release notes distinguish candidate observations from published-package rechecks. Checksums do not establish signatures or reproducibility.

# Resonance verification

Windows GNU, isolated Unicode folder, two Windows WAV files. Published mzk Alpha 2 passed local dry-run but rejected official mpv v0.42.0 during its version check. Test Alpha 3 separately. Loopback model responses and fixture executables exercise protocol only. For speaker acceptance play a known recording, close the launching terminal, listen for continuity, pause and resume from a second terminal, replace the song and let it end. Record audibility separately from IPC confirmation.

# Verification · Genesis Preview

Windows GNU x86-64, PowerShell 7.7. Isolated real mzk release probe details in [compatibility](MZK_COMPATIBILITY.md). Native shuffle through mzkPi reached a missing player error. The initial CLI test exposed a global JSON flag conflict with subcommands. The corrected suite retains that case.

Reproduce with cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace and cargo build --release --locked. CI runs on Windows MSVC and Linux GNU. Tests use seeded synthetic rows, a loopback Chat Completions server and a separate fixture executable. Linux also sends SIGINT. See the release for exact CI evidence. package.py checks extracted files and runs help, version and JSON config. Manual workflow dispatch on the release tag downloads and verifies public assets.

Unverified separately: real model authentication and tool behavior, live Jamendo, real mpv, audible playback and terminal-close survival. For acceptance use a trusted library and mpv, test --random, confirm sound after closing the terminal, request pause and resume via a configured model, then test an explicitly online request with a registered ID. Record redacted outcomes separately.
