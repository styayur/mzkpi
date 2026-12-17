# Working on mzkPi

Read README.md, SECURITY.md and docs/MZK_COMPATIBILITY.md first. Preserve the argv allowlist and exact mzk version check. Never publish credentials, actual library data or provider responses. Keep CI synthetic. Run cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings and cargo test --workspace. Release only native archives from the reviewed commit after both CI jobs pass. Record live evidence separately.

## Documentation

Update the existing guide first. Keep commands, release limits and safety notes
consistent across English and Chinese READMEs. Check examples against the code
and published artifacts. Link to canonical architecture and release records.
Keep work logs, agent handoffs and historical checklists out of the README.
