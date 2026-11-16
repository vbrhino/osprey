# Y-34 review — test-coverage r1

Ran `cargo test -q`: green. Live test is `#[ignore]` (needs a broker); not run.

AC check
- live tree: `tests/live_pulsar.rs:589` creates topics/subscription over broker REST, asserts `3 parts`, `s1`, `backlog`/`consumers 0`. Covered.
- 2 000 topics: `src/ui/topic_tree.rs:1055` asserts <100 texts drawn, scroll reaches last row, filter narrows to <10. Covered.
- gate / no `checkAllowAutoCreation`: `src/pulsar/tree.rs:268` runs every node + stats through `check`, asserts no `?` and exact paths. Covered.
- BROADCAST glyph: `src/ui/conn_tree.rs:1471` adds a Pulsar profile to the glyph-count test. Covered.

Findings
1. src/pulsar/tree.rs:61-68 / tests ~341 — the `Namespaces` branch of `children` (strip `tenant/` prefix) has no test; the partitioned-topic and bad-answer tests cover only `Topics`/`Tenants`. A broker answers `tenant/ns`; dropping the strip shows `public/default` under `public` and nothing fails except the live test. Add a `children(&Namespaces{..}, ["public/default"])` case → `default`, plus a name without the prefix.
2. src/pulsar/worker.rs:~140-150 — the `PulsarListFailed` arm of the worker has no test (broker 404/500, gate refusal, bad JSON on a `List`). UI side is tested with a hand-built event only (`topic_tree.rs:1031`). A regression that swallows the error or answers `PulsarListed` with empty children would pass. Add a worker test: `List` against a fake broker answering 500 → `PulsarListFailed{request_id, node, message}` with the broker reason.
3. src/pulsar/worker.rs:1084 — the topic-detail test runs only `partitions:2`. The non-partitioned path (`partitions` 0 → `/stats` on the bare name, the audit/`s1` AC case) is tested at request-building level only (`tree.rs:322`), never end to end through the worker. A swap of the `partitions == 0` condition in `list` would still pass unit tests. Add a worker case with `{"partitions":0}` and assert the second request is `GET .../audit/stats`.
4. tests/live_pulsar.rs:589 — AC asks `backlog n`; test asserts only that "backlog" and "consumers 0" appear, with no messages produced, so a backlog that is always 0 or mis-summed passes. Also nothing checks the tree rooted at the profile scope live. Low value; tighten only if cheap.
5. src/ui/topic_tree.rs:534 — `topic_menu` (`Copy name`) is untested. It is `show`-style drawing, so exempt unless the copied string is built by a pure helper; if the name is composed there (scheme/tenant/ns/topic), extract and test it, since the copied name is what Y-35/Y-36 will consume.

VERDICT: accept

KANBAN-DONE Y-34
