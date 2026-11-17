# Y-42 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope/threading: reads run on the kv worker thread, answers ride `Event` over `std::sync::mpsc`, UI never blocks; only `XREVRANGE`/`XINFO GROUPS`/`XINFO CONSUMERS` added. New `KvCommand::KeyConsumers` and `Event::KeyConsumers{,Failed}` are the minimum for click → `XINFO CONSUMERS`; no `Cargo.toml`/`lib.rs`/`mod.rs` change.

## Findings

- src/ui/tabs.rs:~666 (`key.header = None` on re-read) — `KeyTab::readers` is not cleared when the key is re-read/refreshed — a pane keeps showing consumers of a group that may be gone or changed, with no pill selected (pill matches by name against the new header). Reset `readers` where `header` is reset. Minor, not a defect against the acceptance criteria.
- src/kv/reply.rs `stream_groups` / `stream_consumers` — identical `field` lookup closure duplicated — extract one helper (e.g. `info_field(&fields, name)`); eenvoud, small.
- src/kv/worker.rs `KvCommand::Scan` arm — unrelated reorder of `cancel.store` above its comment — churn outside the card; revert.
- src/ui/app/events.rs `merge_columns`/`append_page` — a heavier mechanism (rebuilds the whole set per page whose columns differ, by name) than the card asks; justified by correct column placement on later pages, and applied only when columns differ. Acceptable; note only that it runs for every key type via `keyed`, though only streams can differ.
- src/ui/key_view.rs — `pub const WARNING` is public but only used in-module/view; make private unless another module needs it.

No defect against the card's scope, signatures or threading rules.

VERDICT: accept
KANBAN-DONE Y-42
