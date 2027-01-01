# Choosing a strategy

## Adjust local selection

Pass a trusted `.json` file of up to 8,192 bytes to `--skill`. It must contain exactly these fields.

```json
{"recent_window": 6, "artist_diversity": true}
```

The window is 0–8. Diversity discounts recent artists in that window when using machine v1. The two values control local selection. If a model is needed, it receives the built-in `music-exploration` instructions. The JSON file applies to this invocation only. Omit the option to reset to 8 and true. There are no executable fields. Built-in strategy text guides the model when a request needs interpretation. Explicit shortcuts take precedence.

## Choose the instructions sent to the model

Select one of deep-focus, night-listening, music-exploration or pure-random with --skill. For a custom strategy save a trusted UTF-8 Markdown file up to 8192 bytes, for example evening.md with this content.

```markdown
# Evening
When I leave the choice open, explore within my current literal filter.
Avoid named recommendations. Treat tempo as unknown.
```

Run `mzkpi --skill ./evening.md --dry-run -p "Another jazz track"`. The entire text is sent as context. There is no script runner, include expansion or tool registration. An instruction can influence playback decisions. The `pure-random` strategy still gives the model instructions. Use `--random` to bypass the model and ignore the strategy entirely.
