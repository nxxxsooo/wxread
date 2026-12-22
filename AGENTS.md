# wxread project rules

- This repository is public. Never commit chat content, exports, keys, capture logs or real account IDs. Tests use synthetic data only.
- Gate every change with `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- Read-only toward WeChat: no sending and no UI automation. Never add code that disables SIP or re-signs `/Applications/WeChat.app`.
- `crates/wx-*` keep their upstream names so fixes from `pandorafuture/wx-cli` can be ported.
