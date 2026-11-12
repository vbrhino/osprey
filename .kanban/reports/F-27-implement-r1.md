# F-27 implement r1

## Changed
- `src/es/profile.rs` (new): `with_profile(script)` sets `"profile": true` in the body of every `_search` request (script text untouched if it does not parse; non-object bodies left alone); `asks_profile` / `profile_set` (crate-private) turn the response's `profile.shards` into one row per query node (shard, indented type, description, time_ms, percent of the shard's root time), or a one-row `message` set when there is no profile section.
- `src/es/mod.rs`: `pub mod profile`.
- `src/es/reply.rs`: `shape` appends the profile set after the hits for a search whose body has `"profile": true`.
- `src/ui/app.rs`: `profile_search: bool` field.
- `src/ui/app/view.rs`: `Profile` checkbox in the editor bar on Elasticsearch connections.
- `src/ui/app/run.rs`: `send_run` sends `with_profile(sql)` when the toggle is on; editor text and history keep the original.
- Tests: 5 in `profile.rs`, 1 in `reply.rs`, 1 in `ui/app/tests/es.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1213 lib tests pass).

## Open
- Architecture lists no F-27 signatures; `with_profile` is the only new public item.
- Live ES test not run.

KANBAN-DONE F-27
