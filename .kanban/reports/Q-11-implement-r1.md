# Q-11 — implement report (r1)

Branch `kanban/Q-11`, commit `0da0144 Q-11: filter bar: chips with operator and value`.

## Files

| File | Change |
| --- | --- |
| `src/ui/filter_bar.rs` | new, 401 lines (159 code + tests) |
| `src/ui/mod.rs` | `pub mod filter_bar;` (between `explorer` and `grid`) |

Nothing else touched. No `Cargo.toml`, no other module.

## Shape

- `pub enum FilterBarAction { Apply, Remove(usize), Clear }` and
  `pub fn show_filter_bar(ui, filters: &mut [Filter], focus: Option<usize>) -> Option<FilterBarAction>`
  exactly as `architecture.md` lists them.
- `pub fn operators(kind: ValueKind) -> &'static [FilterOp]` — the one item beyond that list. AC4 asks
  for the operator list per kind as a pure, tested function; the standards forbid testing a private
  helper, so the function that carries the behaviour is public. Architecture reviewer: waive or move it.
- Private: `chip`, `takes_value`, `operator_label`, and the three operator tables
  (`TEXT_OPERATORS`, `ORDERED_OPERATORS`, `PLAIN_OPERATORS`).
- Chip = `egui::Frame::group` holding: column name, `egui::ComboBox` over `operators(filter.kind)`,
  value box (`TextEdit::singleline`, `desired_width 140`) only while `takes_value(op)`, and
  `egui::Button::new(icons::X).small()`. Bar = `ui.horizontal_wrapped` with `icons::FUNNEL`, the chips,
  `Apply`, `Clear`.
- Enter idiom of egui 0.37: `typing.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))` —
  `Response::returned` no longer exists.
- Each value box sits under `ui.push_id(("filter value", index))` and each combo under
  `from_id_salt(("filter operator", index))`: without an explicit id, dropping a chip hands the next
  box the dropped one's `TextEditState` (cursor and half-typed text).
- Empty `filters` draws nothing and returns `None`; the first ask of a frame wins (`asked.or(..)`).
- Operator labels in the combo: `contains`, `=`, `<>`, `>=`, `<=`, `is null`, `is not null` — ASCII
  only, per the look rule that no symbol glyph outside `ui::icons` appears in UI strings.

## Tests (7, all in `#[cfg(test)] mod tests`)

Driven with `egui::Context::default()` + `ctx.run_ui(..)` (frames return what was asked and what was
painted, click/keypress helpers like `grid.rs`), plus one pure test of `operators`.

| Test | Bug it catches |
| --- | --- |
| `each_kind_lists_the_operators_it_answers` | a kind offering an operator its SQL refuses (`LIKE` on a number, `>=` on a bit) |
| `every_filter_draws_its_own_chip_with_column_operator_and_value` | a chip missing column/operator/value, or one X for two filters |
| `focus_gives_the_named_chip_the_keyboard` | focus on every box or the wrong one: typed value lands in another filter |
| `enter_in_a_value_box_asks_to_apply` | Enter in a value box doing nothing |
| `the_mark_of_a_chip_asks_to_drop_that_filter` | `Remove` index off by one |
| `apply_runs_and_clear_drops_every_filter` | Apply/Clear drawing but never answering |
| `a_null_test_keeps_its_value_box_away` | a value box in an `IS NULL` chip taking the keyboard for a value the query ignores |

### Mutation check (proof they bite)

Seven temporary breaks, each `cargo test -q filter_bar` failed exactly the named test, file restored
after every round:

| Break | Failed |
| --- | --- |
| `Text => ORDERED_OPERATORS` | `each_kind_lists_the_operators_it_answers` |
| `focus == Some(index)` → `focus.is_some()` | `focus_gives_the_named_chip_the_keyboard` |
| Enter branch deleted | `enter_in_a_value_box_asks_to_apply` |
| `Remove(index)` → `Remove(0)` | `the_mark_of_a_chip_asks_to_drop_that_filter` |
| Apply and Clear clicks ignored | `apply_runs_and_clear_drops_every_filter` + the chip test |
| `takes_value` → `true` | `a_null_test_keeps_its_value_box_away` |
| column label deleted | `every_filter_draws_its_own_chip_with_column_operator_and_value` |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: clippy `Finished dev profile …` with no warnings; unit suite
`683 passed; 0 failed; 5 ignored` (was 676, +7); integration suites ok (43 live-target tests ignored,
2 passed). `filter_bar::` alone: 7 passed. No `unwrap`/`expect` outside tests, no `#[allow(..)]`, no
new dependency. No connection attempted anywhere, nothing on port 1433.

## Left open

- `show_filter_bar` has no caller yet — Q-24 wires it above the grid of a table tab and feeds it the
  tab's `TableQuery::filters`, plus the `focus` index its "Filter on column" / "Filter on this value"
  actions set.
- `operators` being public is the single deviation from `architecture.md`'s fixed list (see above).
- Changing an operator keeps the typed value in the filter; `Filter::predicate` already ignores it for
  the null tests, so switching back restores it — no clearing here.
- The bar returns at most one action per frame; a click on a chip and a click on Apply in the same
  frame resolve to the chip's ask.

KANBAN-DONE Q-11
