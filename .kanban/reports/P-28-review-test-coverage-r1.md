# P-28 review r1 — test-coverage

Ran `cargo test -q store::ai`: 7 passed. All three acceptance criteria have a failing-capable test (JSON array round trip incl. spaces/quotes/unicode/empty; default cleared incl. update path and rollback; by-name order, delete, malformed args as error).

Findings:

- src/store/ai.rs:~244 (`saving_a_provider_as_default_clears_it_on_the_others`) — no test that saving a NON-default provider leaves the current default untouched — a bug that clears `is_default` on every save (or drops the `if provider.is_default` guard) passes: alpha is cleared when "mike" is saved, but the later default save re-establishes a single default anyway. Fix: assert `defaults(&store) == [first_id]` after saving "mike", and after re-saving the default provider with `is_default: false`-edits of another row.
- src/store/ai.rs:~219 (`saving_a_provider_with_a_known_id_replaces_it`) — the documented branch "unknown id gets a new row" (`updated == 0` → `insert_new`) has no test — removing that branch (silently saving nothing, returning a dead id) passes all tests. Add: save with `id: Some(9999)`, assert returned id is a real row and `ai_providers()` holds it.
- src/store/ai.rs:~309 (`a_malformed_args_value_loads_as_an_error`) — only truncated JSON is covered; valid JSON of the wrong shape (`{}`, `["a",1]`) is not. Low risk (same `from_str::<Vec<String>>` path), optional.

VERDICT: accept

KANBAN-DONE P-28
