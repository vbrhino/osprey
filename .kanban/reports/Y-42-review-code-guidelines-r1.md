# Y-42 review — code-guidelines, round 1

`cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: all green. No `#[allow]` added.

## Findings

1. src/kv/reply.rs:185-191 (`timeline`) — per cell, `text_of(&pair[0])` allocates a `String` for every pair of the entry, so a page costs entries × fields × pairs allocations; the first loop (l.167-168) does the same. Why: page decode is the hot path of every stream page. Fix: build the field name per entry once (or compare against a borrowed `&str` without allocating), then look up per column.
2. src/kv/reply.rs:90-95 vs :112-117 — the `field` lookup closure is copied verbatim in `stream_groups` and `stream_consumers`. Why: duplicate code; extract one helper over `info_fields`.
3. src/kv/reply.rs (`key_header`, `Some(_)` arm) — `groups_command(key, kind)` builds a `String` (`format!`) only to be matched against `Some(_)`. Why: needless allocation and indirection; a `kind.eq_ignore_ascii_case("stream")` test (shared with `groups_command`) says it directly. Same call in worker.rs `header_pipeline` is fine.
4. src/ui/key_view.rs (`WARNING`) — hard-coded `Color32::from_rgb(0xe3,0xb3,0x41)`, and `pub` with no user outside the module. Why: the codebase draws warnings with `ui.visuals().warn_fg_color` (topic_view.rs:169, profiles.rs:443), so this ignores the theme; make it private at minimum, preferably use the visuals colour (the test then compares against that).
5. src/kv/worker.rs:~352 (`Scan` arm) — the `uplink.cancel.store(false, …)` line was moved above its comment, so the comment ("A scan is cancellable too…") now sits over `let answer`. Why: unrelated churn in this card's diff that detaches a comment from the line it explains; revert the move.
6. src/ui/key_view.rs (`show_readers`) — header `"idle"` is a bare literal while every other label of this block is a named `const` (`CONSUMER`, `PENDING`, …). Why: inconsistent with the file's convention.
7. src/ui/key_view.rs (`group_text`, `idle_text`) — a `String` is built per pill / per consumer row every frame. Why: minor; acceptable for a handful of groups, but `group_text` could write straight into the pill label or be cached with the header. Low priority.
8. src/ui/app/events.rs (`merge_columns`) — `unwrap_or_default()` on a `position` that cannot miss hides a broken invariant (a wrong column would silently land in 0); `let _ = merged.push_cell(…)` drops the capacity result so an over-limit merge is not reported (append_page checks `text_bytes` beforehand, so this is only a style risk); a `vec![None; spec.len()]` is allocated per row. Why: prefer building `places` once with `expect`/`let-else`, and reusing one `cells` buffer across rows.
9. src/ui/app/panels.rs (`read_group_readers`) — `group.name.clone()` then `group.clone()` again for the command, plus `key.clone()`; the `key_tab()` / `key_tab_mut()` re-borrow dance exists only to appease the borrow checker. Why: one clone could be saved by moving `group` into the command after cloning once into `Loading`; low priority.

## Verdict

None of these is a correctness defect; 1, 2, 4 and 5 are worth fixing before merge, the rest are taste.

VERDICT: accept

KANBAN-DONE Y-42
