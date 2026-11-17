# Y-47 review — architecture (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all clean (2004 passed).

Findings:

- Cargo.toml:32 — `apache-avro = "=0.23.0"` takes default features (adds ~210 Cargo.lock lines: codecs etc.); only schema parse + datum read is used — why it matters: dependency weight; sibling deps are pinned with `default-features = false`. Non-blocking: the card needs an Avro reader and the crate is the right tool; trim features if the build allows.
- src/pulsar/schema.rs:19 `TopicSchema::payload` / `Payload` / `Schema` — the Schema state enum and decode live in `pulsar/schema.rs`, and the UI imports them from there; `Decoded` (cache) sits in `ui/topic_view.rs`. Placement is consistent with the layering (no egui in `pulsar/`), no action needed.
- src/ui/app/events.rs:562 — `file_topic_schema` files onto the first tab of that topic only; safe because `Tabs::open_topic` keeps one tab per (profile, topic). Relies on that invariant; no defect.
- Threading: schema GET runs on the Pulsar worker thread (`worker.rs` `PulsarCommand::Schema`), result via the existing `std::sync::mpsc` events; UI never blocks; gate entry added in `readonly.rs` with refusals for `versions` and POST. Once-per-topic-per-link via `Link::topic_schemas` (Waiting marker; Failed removed so a retry is possible). Sound.
- `architecture.md` lists `pulsar/{console,readonly,reply,protocol,token,worker}.rs` only; `schema.rs` (and the earlier `messages.rs`, `tree.rs`) are absent from it. The card adds a new file and a `Cargo.toml` dependency beyond the document's stated list — a doc gap that predates this card (messages/tree), not a defect in the change.

No over-engineering found: `Decoded` is a justified per-frame decode cache; `Schema` states map one-to-one to what the tab shows.

VERDICT: accept

KANBAN-DONE Y-47
