# Y-08 review — architecture (r2)

Scope judged: `git diff build...HEAD`, focus on rework commit `b54553e`. `cargo fmt --check`, clippy
`-D warnings` and `cargo test -q` green (lib 1546 passed, 0 failed). No `Cargo.toml`/`lib.rs`/`mod.rs`
change, no new `pub` item (all `pub(crate)`), no new threads or channels; shaping stays on the ES worker.

r1 findings:
- Marker leak — fixed. One owner in `src/model/result.rs` (`MATCH_*`, `match_lines`, `unmarked`,
  `without_marks`), applied at `copy_as`, `export_with` (file export and every grid TSV copy), viewer and
  single-cell copy; the private grid copy is gone.
- Per-frame parsing — reduced to one `match_lines` per drawn row; hover text built only on hover. Accepted.
- Grid coupled to `es::reply` — fixed; grid imports only `model::result`.

The touch of `model/{result,copy_as,export}.rs` lies outside the card's named files but is the minimal
home for a concern every reader of a set shares; justified, not a finding.

## Findings (non-blocking)

- `src/es/reply.rs:15` — whether a request asked for marks is a substring sniff of the body text
  (`"\\u0001"` or `MATCH_START` anywhere). — A console request carrying `\u0001` for another reason (a
  query value) gets an all-NULL `match` column. Parsing `highlight.pre_tags` from the body would say
  exactly what is meant. Low impact; console bodies with control characters are rare.
- `src/model/result.rs:189` — `without_marks` rebuilds the whole set for every copy/export when a `match`
  column exists, even for a one-row Ctrl+Shift+C. — Bounded by the ES `size` (index tab 1000), so cheap
  today; worth restricting to the requested rows if sets with a `match` column ever grow.

VERDICT: accept
KANBAN-DONE Y-08
