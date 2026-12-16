# Working on mzkPi

Read README.md, SECURITY.md and docs/MZK_COMPATIBILITY.md first. Preserve the argv allowlist and exact mzk version check. Never publish credentials, actual library data or provider responses. Keep CI synthetic. Run cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings and cargo test --workspace. Release only native archives from the reviewed commit after both CI jobs pass. Record live evidence separately.
