# N-18 review — test-coverage, round 1

Scope: `git diff build...HEAD` → `src/ui/history.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (4 history tests pass).

## Coverage per criterion

| AC | Test | Bugs caught |
|---|---|---|
| `preview` collapse/trim | `preview_collapses_every_whitespace_run_and_trims` | newline-only replace, missing trim, tab not collapsed |
| `preview` cut at chars + `…` | `preview_cuts_at_max_chars_characters_not_bytes` | byte slicing / panic on multi-byte, `…` at exactly max, ellipsis replacing last char |
| `relative_time` ladder + future | `relative_time_climbs_from_just_now_to_days_on_its_boundaries` | `<=` vs `<` on every rung, rounding (2.5 min), negative diff |
| `relative_time` date, UTC | `relative_time_past_a_week_shows_the_utc_date_of_the_entry` | formatting `now` instead of `then`; 23:30Z catches `Local` on non-UTC machines; 7 d exact → date |
| filter box, row actions, empty text | — | `show`/`show_row` drawing code: exempt per brief |

## Findings

- `src/ui/history.rs:188-190` — the `long ago` fallback (timestamp chrono cannot hold, documented in the doc comment) has no test — a regression to `unwrap()` would panic the panel every frame on one corrupt row. Non-blocking; one line `assert_eq!(relative_time(0, i64::MIN), "long ago")` covers it.

Outside this facet (for the overseer, not counted): `src/ui/history.rs:14-18,128` — a non-favorite row shows `★` (filled) and a favorite shows `☆` (empty), the reverse of the usual convention; drawing code, so no test is expected.

VERDICT: accept
KANBAN-DONE N-18
