# F-10 review — architecture, round 1

Checked: `git diff build...HEAD` (10 files), architecture.md, threading. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.

Findings:
- src/model/plan.rs:97-112 — `Plan` gains a pub field `properties`; architecture.md:569 fixes `Plan` as {statement,total_cost,roots}. Needed for memory grant/DOP/CE (card scope), so the addition is justified, but architecture.md is now stale (also lacks `PlanDiff`/`diff_plans`/`show_compare`). Update the doc at close-out. Not a defect in the code.
- src/ui/app/plan_compare.rs:29-31 — `self.tabs.saved()` clones every tab's full SQL text and profile each time the menu is drawn (every frame on the Plan tab), only to read titles; titles are then paired with `ids()` by position (implicit order coupling). Why it matters: per-frame allocation proportional to all editor text; silent mispairing if either iterator ever changes order. Prefer a single tabs accessor yielding (id, &title). Taste/perf, not blocking.
- src/ui/app/plan_compare.rs:114 — `left.1.iter().zip(&right.1)` silently drops statements when the sides have different statement counts; the user sees no hint that part was not compared. Minor gap; consider a note line.
- src/ui/app/plan_compare.rs:61-80 — file read/parse (`read_plans`) runs on the UI thread. Same as existing plan open (plan_file.rs), small files, no DB access: threading rules (DB thread owns client, mpsc) are respected. No action.
- src/model/plan.rs `diff_plans`/`pair_siblings` — positional pairing (documented in doc comment) is simple and adequate for the criteria; no extra traits/generics. No over-engineering found.
- Scope: no changes to Cargo.toml, lib.rs or mod.rs; `app.rs` only adds the field and `mod plan_compare`. `read_plans` extraction from plan_file.rs is a behaviour-neutral refactor shared by both callers. OK.

No real defects in this facet.

VERDICT: accept

KANBAN-DONE F-10
