# mzkPi · Resonance

[简体中文](README.zh-CN.md) · [Downloads](https://github.com/styayur/mzkpi/releases) · [Verification](docs/VERIFICATION.md)

Ask for a song in the terminal. mzkPi translates intent into constrained music tools. [mzk Alpha 2](https://github.com/styayur/mzk/releases/tag/v0.1.0-alpha.2) searches and controls detached mpv. One song per request. No server or GUI. Independent MIT project inspired by [Pi](https://pi.dev/)'s provider, session and tool design, with no affiliation or endorsement.

## First listen

Extract the Windows or Linux x86-64 archive, compare its SHA-256 with SHA256SUMS, and put the binary on PATH. Alternatively use stable Rust and native build tools with `cargo build --locked --release`. Install mzk **0.1.0-alpha.2 / 0.1.0-alpha.3** and mpv **0.40+** separately on absolute PATH entries or set absolute MZKPI_MZK and MZK_MPV paths.

```powershell
mzk library add "$HOME/Music"
mzkpi doctor
mzkpi --random --dry-run
mzkpi --random
```

For natural language, supply OPENAI_API_KEY via a trusted environment secret manager. The default Chat Completions endpoint and model are in config.example.json. For a tool-capable gateway copy that file, edit base_url (including /v1), model, key_env (variable name only), timeout_secs (1–180 per request) and max_rounds (1–12). Point MZKPI_CONFIG at the copy. HTTP and empty key_env are allowed only on loopback. Use UTF-8 JSON.

```powershell
mzkpi config
mzkpi --dry-run -p "Shuffle local tracks matching piano"
mzkpi --json -p "Pause playback"
mzkpi --skill music-exploration -p "Explore local jazz"
mzkpi
```

Interactive commands are /random, /help, /model, /status, /clear and /exit. Last five playback requests and latest filter guide follow-ups. Ctrl+C cancels pending work. JSON emits one object per result with ok and result or error. Exit 0 success, 1 operation, 2 parse error, 130 interruption. Dry runs may contact the model and read the library. They never verify playback.

## Selection

- Direct uses a unique exact local display label or title. Guided shuffle delegates a literal filter to mzk across the library. Pure random bypasses the model with --random.
- Exploration samples the first 40 local matches, avoids the last eight direct/exploration rows when possible and gives recent artists one quarter weight. No verified mood, BPM or vocal tags. Scan numbers can change during playback selection.
- Search returns a count. Status, pause, resume and stop address the shared player. Explicit --online with JAMENDO_CLIENT_ID enables fuzzy Jamendo playback for personal non-commercial use under [provider conditions](https://github.com/styayur/mzk/blob/main/docs/PROVIDER.md). No arbitrary IDs, skip or continuous queue.

The provider receives requests and strategy text. Review [security](SECURITY.md), [tools and limits](docs/MZK_COMPATIBILITY.md), [skills](docs/SKILLS.md) and [research](docs/RESEARCH.md). Live model, streaming and speaker output remain unverified.

Use Alpha 3 for mpv versions starting with v. Doctor checks IPC and audio options. Dry runs check local candidates. --random ignores MZKPI_CONFIG entirely.
