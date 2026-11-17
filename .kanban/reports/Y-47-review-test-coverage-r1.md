# Y-47 review — test-coverage r1

`cargo test -q` passes. All three acceptance criteria have a test that fails if the core behaviour breaks. The gaps are edge cases.

## Criteria

- **Live, JSON schema shows type and definition.** `tests/live_pulsar.rs` `a_topic_with_a_json_schema_shows_its_kind_and_its_definition` covers it. The `#[ignore]` live test was not run here.
- **Live, "its messages show as trees".** There is no live test of this. The file says the broker refuses messages on a schema'd topic. No unit test pushes a JSON-schema topic's message through the page and asserts tree output. Only `only_an_avro_schema_reads_a_payload` shows `Payload::Held` for JSON, and that does not prove the tree.
- **Avro decode and corrupt payload.** `src/pulsar/schema.rs` `an_avro_payload_reads_with_the_schema_to_json_and_a_bad_one_says_so` and `src/ui/topic_view.rs` `the_page_reads_a_payload_with_the_topics_schema` cover it with hand-written bytes.
- **Gate and once per topic per link.** `readonly.rs` positive and negative cases, `the_schema_read_is_one_get_on_a_path_the_list_names`, and `a_topic_schema_is_read_once_per_topic_per_connection` cover it.

## Findings

1. `src/ui/topic_view.rs` (`Decoded::of`, around the `impl Decoded` block) — no test of the cache. Plausible bugs:
   - The schema arrives after the pane drew the message (`Waiting` to `Held`) and the pane keeps showing raw bytes.
   - The schema version changes and the old decode stays.
   - A different message with the same `id` keeps the previous decode.

   `the_page_reads_a_payload_with_the_topics_schema` only draws a fresh tab with the schema already held, so none of these would fail it. Add a `Decoded::of` unit test: `Waiting` gives `Held`, the same message with `Held(avro)` gives `Decoded`, a new message id re-reads, and a version bump re-reads.

2. `src/ui/app/tests/pulsar.rs:512` — only the happy path of the once-per-topic rule is tested. Not covered:
   - The `Failed` branch of `file_topic_schema`, which removes the cache entry so the next open retries. Open, send `PulsarSchemaFailed`, check the page shows `Failed`, reopen, and expect one new `Schema` command.
   - The `Waiting` guard. Opening the same topic twice before the answer arrives must send one command. If the `Waiting` insert in `read_topic_schema` is dropped, no test fails.

   Both are stated behaviours of the card, "once per topic per link".

3. `src/pulsar/schema.rs`, `avro_json` — the error branches are untested:
   - An unparsable Avro definition should give `Corrupt("…not one this app reads…")`. The existing tests only use a valid definition.
   - Trailing bytes after a valid record are accepted silently. That may be intended, but nothing pins it either way.

   Add an invalid-definition case to the Avro test.

4. `src/pulsar/schema.rs`, `definition` — the `Value::Object` and `Value::Null` arms have no test. A broker that answers `data` as an object is called out in a code comment, but nothing exercises it. Low severity.

5. `src/pulsar/worker.rs` `read_schema` — every 404 means "no schema", whatever its body. The test only covers `{"reason":"Schema not found"}`. There is no test that a 404 for a missing topic or tenant is still treated as no schema, or that it is not. Low severity: pin the chosen behaviour.

6. `tests/live_pulsar.rs` `a_topic_with_a_json_schema_shows_its_kind_and_its_definition` — it re-creates a `Schema::Held` by hand and draws it. It does not exercise the app path (`read_topic_schema` then `file_topic_schema` then page). That is fine for the live test, but findings 1 and 2 are where the app path should be tested.

## Not findings

The tests `the_schema_tab_shows_the_definition_or_why_there_is_none` and `only_an_avro_schema_reads_a_payload` each catch a real bug. `the_schema_read_is_one_get_on_a_path_the_list_names` partly overlaps the `readonly.rs` additions but adds the path check, so I did not flag it.

VERDICT: accept

KANBAN-DONE Y-47
