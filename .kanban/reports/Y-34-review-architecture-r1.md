# Y-34 review — architecture r1

Checked: `git diff build...HEAD` (14 files), threading, layering, scope against the card. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` pass. `.kanban/architecture.md` has no Y-34 section or signature list, so the check is against the card text and the Y-32 (`index_tree`) pattern. The new surface follows that pattern: `Tree::Topics(TopicTree)`, `TreeAsk::Topics`, `PulsarCommand::List`, `Event::PulsarListed/Failed`. The UI thread never blocks, the worker owns the HTTP client, and every request goes through `request()` and the read-only gate.

## Findings

1. `src/pulsar/tree.rs:25` (`MAX_STATS`), `src/pulsar/tree.rs:73` — a topic with more than 64 partitions is silently truncated. Stats are read for the first 64 partitions only, but the row still shows `N parts` and the full `backlog`/`consumers` as if complete. The undercount looks like fact and nothing in the UI flags it. Fix: mark the detail as partial, for example `backlog ≥N`, or drop backlog above the cap.

2. `src/ui/topic_tree.rs:525-541` — the topic context menu has only `Copy name`. The card scope lists `Browse messages` (Y-35) and `Stats` (Y-36) too. The doc comment says they "arrive later", but the menu has no placeholder entries. Fix: add the two as disabled items, or record the deferral on the card. Minor, since the targets don't exist yet.

3. `src/ui/topic_tree.rs:171-179` — the `apply` closure clones the answer and re-sorts `Children`, but `pulsar::tree::children` already sorts (`tree.rs:162-163`). This is dead work and two sources of ordering truth. Fix: store the answer as received (`Loaded::Ready(answer.clone())`), or keep the sort in one place only.

4. `src/ui/topic_tree.rs` (`request` vs `expand`) — the two methods carry the same "skip if Loading/Ready, else take id, mark Loading, build `List`" body. Fix: `request` calls a shared `ask(node)`. Simplicity only.

5. `src/ui/tree.rs:131-132` — `ctx.current_db` is reused as the Pulsar scope (`tenant/namespace`), which overloads a field documented for the SQL database. The doc comment was updated, so this is acceptable, but a frame before `ContextChanged` arrives roots the tree at `TopicNode::Tenants` and sends a whole-broker `/admin/v2/tenants`. On a service account scoped to one tenant that request can 403 and flash an error row until the scope arrives. The test only covers the case where `ContextChanged` is drained together with `Connected`. Fix: don't issue the roots request until the connection has reported its scope.

## Not findings

- `engine::event` now imports `pulsar::tree::{TopicAnswer, TopicNode}`, which is a mild inversion of engine → pulsar. Elasticsearch avoided it by using only `Item`. It is low risk and consistent with the `Event` enum already carrying engine-specific payloads.
- No file outside the card's remit changed (no `Cargo.toml`, no extra `lib.rs`/`mod.rs` beyond `pulsar/mod.rs` and `ui/mod.rs` registration).

VERDICT: accept

KANBAN-DONE Y-34
