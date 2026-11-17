# Y-47 review — code-guidelines, round 1

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean. No `#[allow]` added. I did not run `cargo test`.

Findings (all minor, none block):

- src/pulsar/schema.rs:147 — `avro_json` re-parses the definition (`Schema::parse_str`) and rebuilds the reader for every decode. `Decoded` caches per message, so every newly picked message pays for one parse. Parse once when the schema is filed and keep the parsed schema on `TopicSchema`. Cost: one parse per message pick, not per frame.
- src/pulsar/schema.rs:85 — `SchemaKind::label()` returns an owned `String`. `show_schema` calls it every frame and allocates each time. A `Cow<'_, str>` or `&str` return avoids that.
- src/ui/app/events.rs:566 — `file_topic_schema` clones the whole `Schema`, definition included, to insert it into the link, then moves the original into the page. One clone per topic, so it is cheap. Could still be restructured to avoid it.
- src/ui/app/events.rs:572 — the `Schema::Waiting => {}` arm is unreachable in practice. The callers only pass `Absent`, `Held` and `Failed`.
- src/pulsar/schema.rs:171 and src/ui/topic_view.rs:766 — the `AGREEMENT` constant and the Avro record bytes are duplicated across two test modules. Share them through one test helper.

VERDICT: accept
KANBAN-DONE Y-47
