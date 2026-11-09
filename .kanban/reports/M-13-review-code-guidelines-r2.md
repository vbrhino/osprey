# M-13 review — code-guidelines, round 2

Scope: fix commit `799b600` against the round-1 findings. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` (88 passed): all green.

## Round-1 findings

- Width cache per query — fixed: `run` clears `widths` (`src/ui/app.rs:70`); sampling moved to `ensure_widths`, covered by `a_new_query_drops_the_widths_of_the_one_it_replaces` and `a_set_is_sampled_once_and_only_once_it_has_rows`.
- Connect error kept twice — fixed on this card's side: `drain_events` is a `match`, the form owns the shown error and clears it on `Connected`/`Disconnected` (`src/ui/app.rs:53-58`). `Session::connect_error` stays written-but-unread, but `session.rs` is out of this card's scope; follow-up for that module's owner, not blocking here.
- Two `MIN_COLUMN_WIDTH` constants — fixed: renamed `MIN_SAMPLED_WIDTH`/`MAX_SAMPLED_WIDTH` with docs naming `column_widths`.
- Test duplicating `new` — fixed: `with_worker` shared by `new` and the test helper.
- Mixed format args — fixed: `status_text` uses inline args throughout.

## New in the fix (non-blocking)

- `src/ui/app.rs:184` (`status_text`) — `Status::Failed(message) => Some(message.clone())` clones the error every frame where `show_status` used to borrow it; plus a separate `matches!` for `failed` beside the `match`. Small, per-frame, not a defect; `Option<Cow<'_, str>>` or matching `Status` directly in `show_status` would keep the borrow.
- `src/ui/app.rs:152` — `vec![MIN_SAMPLED_WIDTH; n]` allocated each frame while the selected set has no rows; only until its first rows arrive, so harmless.

VERDICT: accept
KANBAN-DONE M-13
