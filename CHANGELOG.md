# Changes

## 0.4.1 — Refinement

Preserve complete groups across page boundaries, avoid immediate repeats when exhausted and keep failed widening from losing direction. Clarify ambiguous commands. No dependency changes.

跨页去重与绕行，减少耗尽后的连播，扩大范围失败时保留原方向，含糊请求给出澄清选项。

## 0.4.0 — Wanderlust

Set detour probability, revisit session directions and explore local words. Deduplicate complete cue groups. Keep independent native shuffle.
增加漫游距离、路径回访、本地联想和有界候选集去重，保留独立随机。

## 0.3.1 — Assurance

Require complete current-turn arguments, reject ambiguous intents, add local commands and opt-in suggestion recovery. Explicit Jamendo playback replaces implicit keyword authorization.
收紧当前轮授权，增加确定性命令和可选本地降级。

## 0.3.0 — Serendipity

- Explore literal associations, step away and come back. Optional scene suggestions use one constrained model call. Explicit /jamendo for online detours. No new dependencies or persistent history.
- 新增本地联想、主题漫游、模型场景词和显式线上探索。纯随机入口及 mzk 协议不变。

## 0.2.3 — Discovery

- Check quoted titles and simple search terms against the current turn. Reject more ambiguous or negative requests.
- Retain a bounded deadline if interrupted while waiting for Jamendo. No protocol or dependency changes.
- Correct the 16-turn evidence and separate held-out evaluation from provider and playback checks.

修正带引号点播和简单搜索的当前轮校验，收紧否定和歧义请求，补上异常退出后的有限保护期。更正原测试覆盖说明，未修改 mzk 接口及依赖。

## 0.2.2 — Discovery

- Normalize simple bilingual requests and require a literal filter for constrained exploration. Keep status, search and explicit controls separate.
- Support opt-in Granite JSON call arrays on loopback and add a 16-turn live model test.
- Coordinate concurrent Jamendo playback and share transient and rate-limit cooldowns across CLI processes without storing credentials.
- 优化中英文意图识别，新增本机 Granite 兼容模式、16 轮实测与跨进程弱网冷却。

## 0.2.1 — Discovery

- Isolate model turns, check literal playback terms, reject out-of-scope calls and finish recognized read requests without another model round.
- Back off failed Jamendo metadata requests within the session. Keep the original single playback attempt and offline fast path.
- Add an opt-in four-turn real provider test alongside the seven independent prompts.
- 隔离旧点播上下文，校验当轮工具调用，对弱网和限流执行会话内冷却。

## 0.2.0 — Discovery

- Negotiate bounded Jamendo metadata recovery with mzk Alpha 4. Keep the Alpha 3 local interface and Alpha 2 fallback. Do not replay a player command.
- Accept structured tool arguments and absent call IDs from local gateways. Expose artist follow-ups only with an identified artist. Add an opt-in live model matrix.
- Full-catalog exploration, conditional play and session controls graduate from the preview. See docs/VERIFICATION.md for device and model coverage.
- 支持弱网元数据恢复、更多模型的结构化调用与完整曲库探索。无模型随机仍走原生播放。

## 0.2.0-alpha.1 — Discovery Preview

Negotiate machine v1, sample all local matches and play by conditional reference. Add artist follow-ups, bounded exploration settings and session inspection. Keep the Alpha 2 text adapter and native offline shuffle.

全库抽样、按引用播放、艺术家条件和短期偏好。保留旧版兼容入口。

## 0.1.0-alpha.2 — Resonance

Isolate native shuffle from configuration, add /random, probe mpv and validate dry-run candidates. Accept object arguments and bounded read batches. Reject batches containing player changes. Use manifest versions in native packaging.

## 0.1.0-alpha.1 — Genesis Preview

First release candidate for Windows and Linux x86-64. Bounded Chat Completions music tools, local exploration, native shuffle, volatile sessions, Markdown strategies and optional Jamendo delegation.
