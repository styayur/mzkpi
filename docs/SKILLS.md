# Strategies

Select one of deep-focus, night-listening, music-exploration or pure-random with --skill. For a custom strategy save a trusted UTF-8 Markdown file up to 8192 bytes, for example evening.md with this content.

```markdown
# Evening
When I leave the choice open, explore within my current literal filter.
Avoid named recommendations. Treat tempo as unknown.
```

Run `mzkpi --skill ./evening.md --dry-run -p "Another jazz track"`. The entire text is sent as context. There is no script runner, include expansion or tool registration. An instruction can influence playback decisions. Use --random to bypass the model completely.
