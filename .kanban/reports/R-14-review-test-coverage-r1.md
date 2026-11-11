# R-14 review — test-coverage, round 1

Checked: `git diff build...HEAD` (src/es/readonly.rs, src/es/mod.rs), allow lists vs `.kanban/architecture.md:999-1014`, `cargo test readonly` green (46 pass).

Coverage vs criteria: every allowed and refused example of the card has a test. Every entry of READ_ANY, READ_FAMILY and READ_BY_GET_OR_HEAD is named in a table, so removing any one entry fails a test. Entries of the architecture lists match the consts.

## Findings

- src/es/readonly.rs:~395 (tests) — `_security/_authenticate` is never tested with POST, nor with a longer or sibling path (`/_security/_authenticate/x`, `/_security/user`) — mutations that move it into READ_ANY or make `covers` prefix-match it survive; the "exactly" in the architecture is unpinned. Add POST refusal ("is read with GET or HEAD") and one refused sibling ("not on the read-only list").
- src/es/readonly.rs:~451 (tests) — test helper `name()` duplicates `method_name()` line for line — a wrong name in both passes, and it adds no bug-catching power; use literal expected strings or accept as low-value duplication.
- src/es/readonly.rs (tests) — no test for a family root with a non-read method beyond `_doc`/`_mapping`/`_source`/`_cat` (e.g. `POST /_cluster/reroute`, `POST /_snapshot/backup/x/_restore`) — the high-risk writes under READ_FAMILY rest on the generic POST branch only. One or two rows in `a_post_on_an_endpoint_that_reads_with_get_or_head_is_refused` would pin it.

All low severity; none leaves a card criterion untested.

VERDICT: accept

KANBAN-DONE R-14
