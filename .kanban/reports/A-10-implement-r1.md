# A-10 implement r1
## Changed
- `src/ui/profiles.rs`: on Save of an Elastic profile, `split_userinfo` moves `user[:password]@` out of an http(s) host into `cfg.user` + the keychain password; saved host has no userinfo. Test added.
- `src/es/protocol.rs`: `EsConfig::from_conn` strips userinfo from the base URL (private `without_userinfo`), so the DbKey server_name never has `@`, also for profiles stored earlier. Test added.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1053 passed).
## Open
- Profiles stored earlier with userinfo in host keep it until re-saved (credentials not auto-migrated); only the key/status URL is clean.
KANBAN-DONE A-10
