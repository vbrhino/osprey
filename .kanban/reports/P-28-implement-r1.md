# P-28 — Store: AI providers — implement r1

## Changed

| File | What |
|---|---|
| `src/store/ai.rs` | filled in the stub: `AiProvider`, `Store::ai_providers`, `Store::save_ai_provider`, `Store::delete_ai_provider`, private `StoredProvider`/`row_as_stored`/`insert_new`, 7 tests |

Nothing else touched; `Cargo.toml` unchanged, no new dependency.

## Implementation notes

- `args` is stored as `serde_json::to_string(&Vec<String>)` and read back with
  `serde_json::from_str::<Vec<String>>`, so spaces, quotes, empty strings and unicode survive.
- `save_ai_provider`: one `unchecked_transaction` — UPDATE by id, INSERT when the id is missing or
  unknown, then (only when `is_default`) `UPDATE ai_providers SET is_default = 0 WHERE id != ? AND
  is_default != 0`, then commit. Returns the row id.
- `ai_providers` orders `BY name`.
- A malformed `args` column becomes `StoreError::Io(io::Error::other("ai_providers row <id>
  (<name>): args are no JSON array of strings: …"))` — no new `StoreError` variant, since
  `store/db.rs` is out of bounds for this card.

## Tests (each names the bug it catches above it)

| Test | AC |
|---|---|
| `args_round_trip_as_a_json_array` | args round-trip; stored column is a JSON array |
| `saving_a_provider_with_a_known_id_replaces_it` | no duplicate row on re-save (also covers `local`) |
| `saving_a_provider_as_default_clears_it_on_the_others` | one default, insert and update path |
| `a_save_that_fails_leaves_the_stored_providers_as_they_were` | clear is in the save's transaction (trigger aborts it) |
| `ai_providers_returns_the_providers_by_name` | by name |
| `delete_ai_provider_removes_only_its_own_row` | delete removes one; unknown id removes nothing |
| `a_malformed_args_value_loads_as_an_error` | malformed args = error, not panic |

Mutation-checked: dropping the clear statement fails 2 tests; always inserting fails 2 tests.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings under `-D warnings`; `cargo test -q` → 349 passed,
0 failed, 3 ignored (lib) + 2 passed (examples) + 43 ignored (live-target tests). `store::ai` alone:
7 passed, 0 failed.

## Open

- No unique index on `ai_providers.is_default` (schema is N-10/P-02's); the single default is
  enforced by the clear in `save_ai_provider` only. A row inserted behind the app's back can add a
  second default — out of bounds here.
- UI (P-29) is out of scope; nothing calls these methods yet.

## Commit

`7a91ddc P-28: Store: AI providers` (branch-local, not pushed).

KANBAN-DONE P-28
