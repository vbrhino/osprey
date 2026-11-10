# P-31 review — architecture (r2)

Delta checked: `git diff c509809..HEAD` (118d950). Still no `Cargo.toml`, `lib.rs`, `mod.rs` or other-module changes;
`std::sync::mpsc` only. `cargo fmt --check`, `clippy -D warnings`, `cargo test`: green (611 passed).

## r1 findings

- Last error from session instead of active tab — **fixed**. `ai_context` and `show_ai_panel` read
  `failure(&self.tabs.active().status)` (`src/ui/app/ai.rs:28`, `:125`); `the_error_of_the_prompt_is_the_error_of_the_tab_on_screen`
  fails on tab A, asks from tab B and asserts no leak, then back on A asserts the error is there.
- Duplicated `last_error` / `local_only` — **fixed**. One `ai_local_only()` (`ai.rs:99`) serves the listing and the
  refusal; one `failure()` (`ai.rs:184`) serves `has_error` and the context.

## New defects from the fix

None. The selection is now stored as a char range and cut against the active tab's buffer at request time
(`chars_between`, borrowed `&str`); `byte_at` clamps to the buffer end and the range is ordered, so a stale range
cannot panic the slice. `send_ai` returning `bool` so a refused send does not start the panel is sound.

VERDICT: accept
KANBAN-DONE P-31
