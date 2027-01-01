# mzkPi

Ask for a song in the terminal. mzkPi translates intent into constrained music tools. [mzk Alpha 4](https://github.com/styayur/mzk/releases/tag/v0.1.0-alpha.4) searches and controls detached mpv. One song per request. No server or GUI. Independent MIT project inspired by [Pi](https://pi.dev/)'s provider, session and tool design, with no affiliation or endorsement.

[简体中文](README.zh-CN.md) · [Downloads](https://github.com/styayur/mzkpi/releases) · [Verification](docs/VERIFICATION.md)

## First listen

Download the Windows or Linux x86-64 archive and `SHA256SUMS` from the same release. Check the archive’s SHA-256 before extracting it, then put the binary on PATH. Alternatively use stable Rust and native build tools with `cargo build --locked --release`. Install mzk **0.1.0-alpha.4** and mpv **0.40+** separately on absolute PATH entries or set absolute MZKPI_MZK and MZK_MPV paths.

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

Interactive commands are /random, /help, /model, /status, /clear and /exit. The model receives the current request and strategy. Follow-up calls in the same turn can include result counts or player states. Use /another or /different to reuse the local filter. Repeat the full title for a new direct request. Status and search intents are read-only when recognized. For recognized status questions, a missing or unrelated call can fall back to a local status read, marked local_status_fallback in JSON. Use /status for deterministic status. Ctrl+C cancels pending work. JSON emits one object per result with ok and result or error. Exit 0 success, 1 operation, 2 parse error, 130 interruption. Dry runs may contact the model and read the library. They never verify playback.

Use `/play Full Title`, `/search text`, `/pause`, `/resume`, `/stop`, `/status` or `/random` for model-free commands. Quote titles in natural language. A bare Jamendo mention grants no permission. Use `/jamendo query` with --online and your client ID. See [Assurance](docs/ASSURANCE.md).

Model calls may incur charges. Review [security](SECURITY.md) before enabling a provider.

Quote one exact title or give a short literal search. Ambiguous questions, alternatives and negatives can be rejected, including polite requests. Some unrecognized wording can still produce a wrong plan. Check uncertain requests with --dry-run. After interruption a shared Jamendo deadline may remain for up to 45 seconds from dispatch. A dropped stream may end when the buffer runs out. There is no automatic stream resume.

Distance controls detour probability. A small outside pool can increase repeats. /back changes direction without playing. Use /near to draw again. The four-page limit applies per group for deduplication and to the whole catalog for detour comparisons and vocabulary.

## Choose how far to wander

```text
/drift night
/distance 0.7
/drift
/near
/far
/associate a storm at sea
/trail
/back
/near
/random
```

A new cue starts on topic. Bare /drift takes a detour with the chosen probability (default 0.25). /near follows the current clues. /far opens the library and excludes the last known artist when available. A complete catalog of up to 1,024 rows also lets detours prefer fresh tracks outside the visible clues and a different album. Similarity here means shared text. No listening features are inferred.

Use /trail to see eight recent directions, /trail 2 to select one, /back to step back or /leave to leave the theme. These never play a song. /trail clear forgets directions. /random resets the session. --random remains independent.

Try /drift with night, rain, quiet, tension, jazz or piano, or give up to four alternatives like `/drift river | sea | 水`. Complete cue groups up to 1,024 each use unique IDs and favor small groups. Larger groups use mzk’s full-library sampler. JSON total refers to the winning group or eligible detour pool. See [design and experiments](docs/REFINEMENT.md).

/associate uses local scene words. With a configured provider try `/imagine a storm at sea | ocean`. Only the scene goes to the model. The client checks suggestions against the library and may use a related keyword or local scene clues. Set `"imagine_fallback":true` to allow the explicit word after | on malformed suggestions too. No match stops the request.

## Local Granite compatibility

For a trusted local llama.cpp endpoint serving Granite 3.3 Instruct, add `"granite_tools": true` to the JSON configuration. Use your server's actual model alias. A minimal loopback example follows.

```json
{"base_url":"http://127.0.0.1:18741/v1","model":"local","key_env":"","granite_tools":true}
```

This opt-in mode can accept one complete JSON call array for a named tool on a recognized request. It refuses surrounding prose and extra fields. Standard Chat Completions remains the default. Start with --dry-run. Use explicit actions and quote titles, such as 播放《月》. For simple literal filters and status questions the program normalizes wording before inference. It checks playback terms against your original request. Benchmarks include this program-assisted routing.

## Online recovery

With --online, a registered JAMENDO_CLIENT_ID and mzk Alpha 4, the lookup may retry a transient metadata failure once before playback. Rate limits and provider rejections stop the operation. On an unconfirmed stream, check mzk player status before trying again. There is no automatic replay. Processes sharing a writable user state directory coordinate one pending Jamendo playback request at a time. A transient failure holds new requests for five seconds and rate limits for one minute. A process without usable shared state retains session cooldown. See [storage and recovery](docs/MZK_COMPATIBILITY.md). Local playback remains available. For an unambiguous request, use `/jamendo` followed by the search terms. Mentioning the service alone does not authorize playback. mzkpi doctor reports jamendo_recovery_supported separately from authorization.

## Selection

- Direct uses a unique exact local display label or title. Guided shuffle delegates a literal filter to mzk across the library. Pure random bypasses the model with --random.
- Discovery uses all eligible local matches through [machine v1](https://github.com/styayur/mzk/blob/v0.1.0-alpha.4/docs/MACHINE.md). Exploration avoids the last eight tracks when possible and gives recent artists one quarter weight. With no fresh tracks it relaxes only the recent-track filter. No verified mood, BPM or vocal tags.
- In a session try /explore, /another (same inferred artist), /different (exclude previous artist), /wider (clear filter), /preferences, /random (reset) and /clear. Artist constraints apply to that turn. No preferences are saved. A trusted [JSON skill](docs/SKILLS.md) can adjust the recent window and diversity.
- Legacy mzk Alpha 2 retains page-one exploration and numbered playback races. Upgrade for full coverage and conditional playback.
- Search returns a count. Status, pause, resume and stop address the shared player. Explicit --online with JAMENDO_CLIENT_ID enables fuzzy Jamendo playback for personal non-commercial use under [provider conditions](https://github.com/styayur/mzk/blob/main/docs/PROVIDER.md). No arbitrary IDs, skip or continuous queue.

The provider receives requests and strategy text. Review [security](SECURITY.md), [tools and limits](docs/MZK_COMPATIBILITY.md), [skills](docs/SKILLS.md) and [research](docs/RESEARCH.md). See [live evidence and outstanding checks](docs/VERIFICATION.md).

Doctor checks IPC and audio options. Dry runs check local candidates. --random ignores MZKPI_CONFIG entirely.

[MIT](LICENSE)
