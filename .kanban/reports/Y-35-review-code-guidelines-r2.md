# Y-35 review r2 — code-guidelines

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` green.

## r1 findings

| # | State | Evidence |
|---|-------|----------|
| 1 | fixed | `messages::holds` matches case-insensitively without copying; `Filter::rows` searches once per grep/list change (grep, length, last id) |
| 2 | fixed | `walk` passes `ask.count()` to all three walks |
| 3 | fixed | `Ask::count` is one merged arm |
| 4 | fixed | `body[..body.len().min(MAX_PAYLOAD_BYTES)].to_vec()` |
| 5 | fixed | `walk_front`/`walk_from` track `Option<Position>` (`Copy`), no id clone |
| 6 | fixed | `failure` borrows `reason` via `as_str()` |
| 7 | fixed | `walk_from` hop: `ended` → break, otherwise `Err(failure(..))` |
| 8 | fixed | `show_row` builds `RichText` from borrowed `&str` |
| 9 | fixed | `DragValue::new(&mut tab.count)` |
| 10 | fixed | `MOMENT` shared by `publish_text`, `an_hour_ago`, parsing |
| 11 | fixed | pane cached under the broker position (`header_position`), list index only as fallback |
| 12 | open, taste | `match`/`None => return` in `show_topic_page` — not a defect |

## New defects from the fixes

None found. `Filter` invalidation covers the full-window replacement case (last id compared).

VERDICT: accept

KANBAN-DONE Y-35
