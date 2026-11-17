# Y-47 — implement report (round 1)

Worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-47`, branch as handed over. Two commits:
`c0b65e5` (read + gate + tab + payloads), `6c040c3` (tests). Not pushed.

## What changed

| File | What |
|---|---|
| `Cargo.toml`, `Cargo.lock` | `apache-avro = "=0.23.0"` (see the dependency check below) |
| `src/pulsar/schema.rs` (new) | `TopicSchema` (topic, kind, version, definition), `SchemaKind` (Avro/Json/String/Bytes/Other(word)), `Schema` (Waiting/Absent/Held/Failed), `Payload` (Decoded/Held/Corrupt); `request(topic)` = `GET /admin/v2/schemas/{tenant}/{ns}/{topic}/schema`; `answer(topic, body)` reads the broker's `type`/`version`/`data` and puts a JSON definition on lines; `TopicSchema::payload` decodes an Avro payload to JSON and says why one does not fit |
| `src/pulsar/mod.rs` | `pub mod schema;` |
| `src/pulsar/readonly.rs` | allow-list entry `admin v2 schemas * * * schema` (GET, no query keys); tests: it is on the list, `…/schemas/a/b/c/versions` and a POST to it are refused |
| `src/pulsar/protocol.rs` | `PulsarCommand::Schema { topic }` |
| `src/pulsar/worker.rs` | `read_schema`: one GET through the gate; a 404 is `Ok(None)` (a topic without a schema), any other refusal is the failure the user reads; two worker tests (path asked, definition answered; 404 answered, 500 failed) |
| `src/engine/event.rs` | `Event::PulsarSchema { topic, schema }`, `Event::PulsarSchemaFailed { topic, message }` |
| `src/ui/session.rs` | the two events in the session's exhaustive match |
| `src/ui/link.rs` | `Link::topic_schemas: BTreeMap<String, Schema>` — the cache the card asks for, one entry per topic per connection (`Waiting` while the read is on its way) |
| `src/ui/tabs.rs` | `TopicTab.schema: Schema`, `TopicTab.decoded: Decoded`; `Tabs::topic_page(profile_id, topic)` so an answer lands on the page of its topic |
| `src/ui/app/panels.rs` | `read_topic_schema`, called from `open_topic_tab`: cached answer → no second call; otherwise one `Schema` command per topic per connection |
| `src/ui/app/events.rs` | `file_topic_schema`: answer cached on the link and filed on the page; a failed read is dropped from the cache so the next page asks again |
| `src/ui/topic_view.rs` | Schema sub-tab (type, version, definition on lines, capped at 64 KiB drawn with the rest named; `schema…` / `no schema` / the failure reason); the payload pane reads the payload with the schema — Avro → JSON tree, a payload the schema does not fit → the bytes with the reason weak above them; `Decoded` keeps the pane's reading per message so a payload is decoded once, not per frame |
| `tests/live_pulsar.rs` | `TestTopic::upload_schema` (the broker's own `POST /admin/v2/schemas/…/schema`, body field `schema`); `mod topic_schema`: JSON-schema topic shows kind + version + definition on the tab; a topic without a schema is answered and not refused |
| `src/ui/app/tests/pulsar.rs` | `a_topic_schema_is_read_once_per_topic_per_connection`: one read per opened topic, a second topic asks for its own, a reopened page of the first topic asks for nothing and still shows the schema |
| `src/ui/conn_tree.rs`, `src/ui/app/tests/mod.rs`, `src/ui/app/connection.rs` | the new `Link` field in the three construction sites |

## Avro dependency — the check the brief asks for

`cargo add apache-avro@0.23.0` then `cargo tree`; `Cargo.lock` diff before/after (name+version):

```
aliasable apache-avro bigdecimal bon bon-macros darling darling_core darling_macro
heck(0.4.1) heck(0.5.0) ident_case ouroboros ouroboros_macro prettyplease
proc-macro2-diagnostics quad-rand regex-lite strsim strum strum_macros yansi
```

21 crates, **no crypto/TLS crate among them**. The crypto/TLS set of the lock is byte-identical
before and after (`rustls 0.23.46`, `aws-lc-rs`, `webpki-roots`, `ring`, `sha2`, `sha1`, `md-5`,
`digest`, `crypto-common`, `block-buffer`, `hmac`, `argon2`, `chacha20poly1305`, `zeroize`, …):
apache-avro's `digest`/`crypto-common`/`sha2` usage was already in the tree, so it brings no new
family. The gate passes, so the crate is used instead of a hand-written reader.

What is left raw: nothing in the Avro binary itself — the crate parses the definition and reads every
Avro type. The crate's own `TryFrom<Value> for serde_json::Value` is what turns the read value into
JSON, and in that form `bytes`, `fixed`, `decimal` and `duration` come out as arrays of byte numbers
(their JSON form in the crate); strings, numbers, enums, unions, arrays, maps and records read as
themselves. Protobuf stays out of scope (card says so): a `PROTOBUF` schema is kept as
`SchemaKind::Other("PROTOBUF")` and its payloads are shown as the broker holds them.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -q -- -D warnings && cargo test -q
```

exit 0 — fmt clean, clippy clean with `-D warnings`, 2004 lib tests + 3 + 1 + 4 + 2 + 7 + 16
integration tests pass, nothing failed. The release-only sort perf test did not fail in this run.

Live Pulsar suite against the local broker (`docker ps`: `mssql-ui-pulsar`,
`apachepulsar/pulsar:4.0.4`, `127.0.0.1:18080`):

```
PULSAR_TEST_URL=http://127.0.0.1:18080 cargo test -q --test live_pulsar -- --ignored --test-threads=1
→ 18 passed; 0 failed
```

The live SQL/Redis/Elasticsearch suites were not run: this card touches no query, no SQL/Redis/ES
code path.

## Left open / deviations

- **Live: "its messages show as trees" for a schema'd topic is not covered live.** The 4.0.4 broker
  will not take a message onto a topic that already carries an uploaded schema — its REST produce
  endpoint (`POST /topics/…`, the only produce route the live tests use) wants to add a `STRING`
  schema of its own and fails with `SchemaException: Unable to add schema …`; the reverse order
  (publish first, then upload) fails with `422/500 Type not supported: object`. So the live test
  covers the schema read and the Schema tab; payloads of a JSON-schema topic are covered by the unit
  tests (`the_page_reads_a_payload_with_the_topics_schema`) and by the existing live message-page
  test, which paints a JSON payload as a tree.
- **STRING payloads.** They go through `value_view` like an unschema'd payload: the pane shows text
  for anything that is not a JSON document. A STRING-schema payload that itself holds JSON therefore
  still reads as a tree. Forcing text would need a "show as text" mode in `value_view`, which is not
  one of this card's files.
- Files touched beyond the brief's boundary list, all needed to make the read happen and be cached:
  `src/engine/event.rs` (two events), `src/ui/session.rs` (exhaustive match), `src/ui/link.rs`
  (the cache), `src/ui/tabs.rs` (tab fields + page lookup), `src/ui/app/panels.rs`,
  `src/ui/app/events.rs`, `src/ui/app/connection.rs`, `src/ui/conn_tree.rs`,
  `src/ui/app/tests/mod.rs`.
- `.kanban/architecture.md` module tree (`pulsar/mod.rs pub mod …`) does not list `schema.rs` yet;
  the architecture file is overseer-owned, so it was left alone.
- The schema is read when a topic page opens, not on refresh: the card caches it per link, so a
  schema changed on the broker shows up after a reconnect.

KANBAN-DONE Y-47
