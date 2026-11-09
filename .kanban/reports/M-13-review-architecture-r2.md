# M-13 review — architecture (r2)

Re-review of r1 findings against `799b600`. Scope still `src/ui/app.rs` + `src/main.rs`; no public
item added (`with_worker`, `ensure_widths`, `status_text` are private). `fmt`, `clippy -D warnings`,
`test` green.

## r1 findings

1. Fixed — `app.rs` `show_results`: a set without sampled widths is drawn with
   `vec![MIN_SAMPLED_WIDTH; columns]` (not cached); `show_grid` always gets one width per column.
2. Fixed — `run()` calls `self.widths.clear()` next to `selected_set = 0`; `ensure_widths` resizes
   before indexing. Covered by `a_new_query_drops_the_widths_of_the_one_it_replaces`.
3. Resolved — the form is the single shown owner of the connect error (set on `ConnectFailed`,
   cleared on `Connected`/`Disconnected`); the r1 "accept the copy" option. `Session::connect_error`
   stays unread by the UI, which r1 allowed.

## New defects from the fix

None.

VERDICT: accept

KANBAN-DONE M-13
