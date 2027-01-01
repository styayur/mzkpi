# mzk compatibility by release

Use mzk Alpha 4 for the current feature set. Each section below describes the version in its heading. The tool table at the end applies only to the Alpha 2 text adapter.

## Refinement 0.4.1

Unchanged machine-v1. Search uses offsets in steps of 256 up to 1,024 eligible rows. Repeated IDs within a group, changed totals and incomplete pages stop selection. There is no cross-page snapshot. A relaxed repeat may trigger one read with exclude before conditional play. No retry after play.

## Wanderlust 0.4.0

Same mzk Alpha 4, credentials and configuration. Requires machine-v1 search with rows for multi-cue draws, detours and vocabulary. Uses at most 256 rows per search and conditional play. Older Alpha 2 does not support journeys. The JSON sampler is unique, reservoir or detour. union counts distinct candidates before recency. total covers one winning group or the eligible detour tier. No persistent migration.

## Assurance 0.3.1

No mzk protocol change. New optional boolean imagine_fallback defaults to false. Unclassified prose and bare provider mentions lose playback authority. Use /jamendo with explicit credentials and --online. Local controls bypass inference.

## Discovery / 兼容性

Prefer mzk Alpha 4. Alpha 3 retains the full local API without network recovery. Other binaries must report matching CLI and machine-v1 versions, api 1 and all six features. Alpha 2 alone uses the older pinned text adapter. The table below is historical for that adapter. For v1, local counts, direct and discovery cover the complete scan. Only an ID returned from a local selection enters play. Replacements are never retried. See [wire contract](https://github.com/styayur/mzk/blob/v0.1.0-alpha.3/docs/MACHINE.md).

推荐 Alpha 4。Alpha 3 可继续使用完整本地接口，缺少弱网恢复。兼容程序必须通过能力检查。模型无法传入播放 ID，发现和点播均在本机完成。曲目引用基于路径、大小与修改时间，不能检测同时间同大小的替换。

## 0.2.3

Same mzk contract. Under the OS lock the client attempts to write a 45-second deadline before launching mzk p. On normal return it clears the pending deadline and applies the 5 or 60 second failure policy if applicable. Abrupt exit releases the lock but leaves any recorded deadline. This limits overlapping submissions, without guaranteeing cancellation of an orphan, atomic disk updates or recovery from clock jumps. An unusable directory limits protection to the session. Metadata retry ends at playback handoff. There is no mid-stream reconnection policy in mzkPi.

接口不变。发起 mzk p 前在锁内尝试记录 45 秒期限，正常返回后清除，再按故障类型设置 5 秒或 60 秒冷却。异常退出释放锁，保留已写入的期限。不能保证孤立子进程终止、磁盘更新原子性或系统时钟跳变时的保护。目录不可用时仅会话内冷却。元数据重试不覆盖播放中断流。

## 0.2.2

The optional granite_tools boolean is valid only on loopback. For a scoped request the client sends one function definition and names it with tool_choice. Standard tool_calls are still supported. A server that places its call array in message.content must return exactly one JSON object inside an array with name and arguments. Only the specified query or empty control arguments are accepted. No Markdown, prose, array batches, arbitrary tools or automatic fallback from default mode. Unclassified requests use the default protocol. Some templates or gateway versions may not work.

The state directory is %LOCALAPPDATA%/mzkpi on Windows, $XDG_STATE_HOME/mzkpi on Unix or $HOME/.local/state/mzkpi by default. The empty jamendo.lock file carries an OS lock for the pending mzk p subprocess. Process exit releases it. jamendo.until contains only a wall-clock expiry in Unix milliseconds. Profiles share the hold across credentials. Expired, malformed and implausibly distant values are ignored on the next attempt. A concurrent request fails immediately. There is no queue. Ordinary library operations, doctor and dry-run do not create the files. An inaccessible directory or unsupported locking can limit protection to the process. Avoid network filesystems with unreliable locks.

Windows 使用 LOCALAPPDATA 下的 mzkpi 目录，Unix 使用 XDG_STATE_HOME 或默认的 ~/.local/state 下的 mzkpi 目录。jamendo.lock 由系统释放锁，jamendo.until 只记录毫秒时间戳。切换凭据或 /clear 不会绕过同一目录的冷却。冷却结束后由用户重新请求，不会后台重放。

## 0.2.1

Session cooldown is process-local and does not replace the provider's limits. A failed connection, timeout, interrupted metadata or HTTP 408/502/503/504 starts a five-second hold. HTTP 429 and provider code 6 start a sixty-second hold. Only new online playback is gated. No new retries or media caches. The optional recovery flag still belongs to mzk. The terminal may display a model or player error if a service stays unavailable.

冷却只限制当前进程内的新在线播放。mzkPi 不负责网络重试，不修改 mzk 的浏览接口。未确认启动时请先用 /status 查询。

## Network boundary

The optional jamendo_retry capability enables MZK_JAMENDO_RETRY=1 only for an authorized mzk p child. The 45-second subprocess limit covers up to two initial lookups, one shared retry and player confirmation. The ordinary 35-second limit remains for local commands. The application never reissues a player command on ambiguous failure. The public [provider policy](https://github.com/styayur/mzk/blob/v0.1.0-alpha.4/docs/PROVIDER.md) defines the precise limits. No audio download or permanent cache.

## Resonance

Resonance accepted exactly Alpha 2 and Alpha 3. Alpha 2 rejects mpv builds reporting a leading v, including official Windows v0.42.0. Doctor checks mpv version, IPC and audio options and player status. It cannot establish device output. Dry runs validate local matches or state and check online authorization without starting a stream. The following table describes the retained text adapter.

## mzk 0.1.0-alpha.2 only

The isolated real Windows CLI returned version mzk 0.1.0-alpha.2, status stopped, the documented empty local message and a tab-separated row with number 1, label 春 — 月 and empty album. Shuffle with that fixture failed for missing mpv. Source confirms display controls including tabs and newlines are stripped from fields. Reject malformed rows and ambiguous direct matches. No stable file handle crosses the CLI. A rescan can race a library edit even after rechecking.

Jamendo search/discover print multiline credits. Track accepts a numeric ID but there is no structured provenance channel. No automatic ID parsing, online browse, track details or next-track API. Jamendo p uses its own fuzzy weighted matching and fallback. Never promise an exact online match. Alpha 1 and unknown versions are refused. Those constraints motivated the versioned JSON interface and conditional playback in later releases.

### Tool contract

All rows require the exact version above. Arguments are JSON objects. Only the first five tools accept query (a nonblank string up to 256 characters, no controls). Unknown fields or calls, unexpected state, process failure and timeout fail the turn. Changes return planned and query in dry-run.

| Tool | Input | Result | Player effect |
|---|---|---|---|
| search_music | required query | count up to 40 | none |
| play_track | required query | playing credit, rejects full pages or nonunique title | start or replace |
| discover_music | optional query | playing credit, empty page fails | start or replace |
| shuffle_music | optional query | playing credit, native random | start or replace |
| jamendo_music | required query, --online and client ID | playing with attribution | start or replace |
| get_player_status | empty | state | read |
| pause_music | empty | state paused | pause |
| resume_music | empty | state playing | resume |
| stop_music | empty | state stopped | stop |

Only a single display separator can reliably distinguish an artist and title. Embedded separators can be ambiguous. Native shuffle and Jamendo selections are outside recent-row tracking. No mpv capability claims from doctor beyond file presence.
