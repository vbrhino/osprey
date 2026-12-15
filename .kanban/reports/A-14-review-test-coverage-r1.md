# A-14 review — test-coverage r1

Checked: `git diff build...HEAD` (one commit, bcf040e, 8 test/fixture files); `git grep -il '<client>\|<system>\|<owner>\|/Users/' -- src tests examples assets Cargo.toml` → empty (rc=1); `cargo test -q` → 1054 passed, 0 failed (ignored = engine tests that need a live DB).

Findings:
- src/ui/app/tests/connection.rs, src/ui/conn_tree.rs, src/ui/profiles.rs — profile name is `example`, the card says `Shop` — cosmetic. The criteria only require the names to be gone, so this is not a defect.
- src/ai/runner.rs:426 — the runner tests are already `#[cfg(all(test, unix))]` (they use `sh -c`). This commit changes nothing here, so the gating scope item holds from earlier work. Nothing in the criteria would fail if it were removed. No finding.
- examples/seed_fixtures.rs — comments no longer carry the owner's tunnel port story (only the generic `FORBIDDEN_PORT` guard remains). Not touched in this commit, so it was already done. No finding.
- Behavioural coverage: the commit is a pure rename. Each renamed assertion changed in step with its fixture (`"example"` ↔ `shows/names/texts`; `"Alice"` ↔ `rs.cell` and `text_bytes`). The renames keep the old assertions meaningful. `text_bytes` is computed from the same literal, so its length stays consistent.
- No test would catch a regression of the "names gone" criterion; the `git grep` check in the criteria is the guard. A CI/lint test is out of scope for the card.

No actionable defects.

VERDICT: accept

KANBAN-DONE A-14
