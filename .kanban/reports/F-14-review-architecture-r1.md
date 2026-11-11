# F-14 review — architecture (round 1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass. Diff stays inside the files the card needs; no `Cargo.toml`/`lib.rs` change; channel is `std::sync::mpsc`; worker is a short-lived thread like sort/export.

Findings:

- src/ui/app/filter.rs:~180 (`sync_filter`: `let set = set.clone();`) — deep-copies the whole `ResultSet` (`text`, `ends`, `nulls` are plain `Vec`/`String`) on the UI thread, on every change of the filter text. At 1 000 000 rows x 10 columns that is a 100+ MB memcpy per keystroke, plus one more copy alive per overlapping thread. Sort pays this once per header click; the filter pays it per keystroke. Breaks "the UI never blocks" for the 1 M-row case the card targets (the perf example measures only `filter_rows`, not this clone).
- src/ui/app/filter.rs:~175 (`sync_filter`) — no debounce and no cancel: each keystroke spawns a new thread (each fanning out to up to 8 scan threads) while the superseded scans run to completion. Typing `invoice` over 1 M rows queues 7 full scans, then discards 6 answers. Wasteful; combined with the clone above it multiplies memory. Fix with the clone: either share the set without copying (e.g. `Arc`-held sets) or start a scan only after the text has been stable for a short moment, and let a stale scan stop early (shared `AtomicBool`/serial checked per chunk).
- src/ui/app/filter.rs:`Answer::holds` — compares tab, slot, sort and row count but not `query_id`. After a re-run that returns the same row count while the results area is not drawn (so `sync_filter` does not run), `order_in` can still apply an old row list to new rows used by copy/export/aggregate. Narrow, but the sort side guards this with `query_id`; keep `query_id` in the check.
- src/ui/app/filter.rs `live` / `wanted_filter`, src/ui/app/view.rs:~580 — the "sorted column of this slot" computation (`sorted_slot == Some((tab.id, slot))` then `tab.order` mapped to `(col, descending)`) is now written three times, and `sort.rs::sorted_of` is a fourth copy. One shared helper (taking `&Tab`, `sorted_slot`, `slot`) removes the drift risk.
- src/ui/app/filter.rs:`Asking::same_rows` — clones `self` and `other` (including both needle strings) to compare all-but-needle. Compare the fields directly.
- src/ui/app.rs `filter_box` — one box for the whole app, not per tab: its text keeps filtering whatever tab/result is selected next, which can surprise. Judgement call; acceptable if intended, but then it should be written down.

VERDICT: rework

KANBAN-DONE F-14
