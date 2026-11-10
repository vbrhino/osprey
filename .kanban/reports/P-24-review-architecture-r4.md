# P-24 review — architecture, round 4

Checked `6a083cf` and `f80ca81` on top of `8a0da1e`. `cargo fmt --check`, clippy (`-D warnings`) and `cargo test` all pass (592 passed, 4 ignored). Files changed: `app.rs`, `app/view.rs`, `app/tests/tabs.rs`, and `tabs.rs`. The overseer allowed the `tabs.rs` change for the tab id only.

## Round 3 notes

- **`saved()` called every frame: fixed.** `show_tab_results` (`src/ui/app/view.rs:54`) now compares `self.tabs.active().id`. Nothing is cloned and nothing is counted.
- **Closing another tab reset the results area: fixed.** `results_of: u64` (`src/ui/app.rs:139`) is the tab's id. `ShownTab` and `tab_address` are gone, and the address comparison in `show_plans` is gone too. Ids come from `Tabs::next_id`, which is never reused, including for restored tabs and the fresh tab left after closing the last one. The tests `closing_another_tab_keeps_the_results_area_of_the_tab_on_screen` and `closing_a_tab_and_adding_one_leaves_the_new_tab_a_fresh_results_area` cover it.

## Fix check (no new defects)

- `src/ui/tabs.rs:27`: `pub id: u64` is a public field that `architecture.md` does not list. The overseer's rework brief asked for exactly this, and nothing else in `tabs.rs` became public: `fresh_tab` is private and replaces the free `new_tab`.
- `src/ui/app.rs:738` `append_rows`: `set.text_bytes() + rows.text_bytes() > ARENA_LIMIT` is the same rule as `append`'s `u32::try_from(base + text.len()).is_err()`, so production behaviour does not change. `text_bytes` is an existing public method listed in `architecture.md`. `append_limit` is a plain field, not the `#[cfg(test)]` the overseer suggested ("e.g."). It costs one `usize` and one comparison per chunk; this is not over-engineering and does not block.
- Threading is unchanged: no new channel, no blocking call on the UI thread.

No findings.

VERDICT: accept

KANBAN-DONE P-24
