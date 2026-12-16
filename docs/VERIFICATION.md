# Resonance verification

Windows GNU, isolated Unicode folder, two Windows WAV files. Published mzk Alpha 2 passed local dry-run but rejected official mpv v0.42.0 during its version check. Test Alpha 3 separately. Loopback model responses and fixture executables exercise protocol only. For speaker acceptance play a known recording, close the launching terminal, listen for continuity, pause and resume from a second terminal, replace the song and let it end. Record audibility separately from IPC confirmation.

# Verification · Genesis Preview

Windows GNU x86-64, PowerShell 7.7. Isolated real mzk release probe details in [compatibility](MZK_COMPATIBILITY.md). Native shuffle through mzkPi reached a missing player error. The initial CLI test exposed a global JSON flag conflict with subcommands. The corrected suite retains that case.

Reproduce with cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace and cargo build --release --locked. CI runs on Windows MSVC and Linux GNU. Tests use seeded synthetic rows, a loopback Chat Completions server and a separate fixture executable. Linux also sends SIGINT. See the release for exact CI evidence. package.py checks extracted files and runs help, version and JSON config. Manual workflow dispatch on the release tag downloads and verifies public assets.

Unverified separately: real model authentication and tool behavior, live Jamendo, real mpv, audible playback and terminal-close survival. For acceptance use a trusted library and mpv, test --random, confirm sound after closing the terminal, request pause and resume via a configured model, then test an explicitly online request with a registered ID. Record redacted outcomes separately.
