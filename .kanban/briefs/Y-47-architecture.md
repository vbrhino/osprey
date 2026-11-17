# Review brief Y-47 — facet: architecture

You review ONE facet of card Y-47. You do not fix anything; you do not commit.

## The card
## Story

As a CE developer, I want the topic's schema shown and payloads decoded with it, so that Avro and JSON-schema messages read as fields.

## Scope

- Schema sub-tab: `GET /admin/v2/schemas/{t}/{ns}/{topic}/schema` once per topic (cached on the link): type, version, the definition pretty-printed
- Messages: a JSON schema → payload through `value_view` as JSON; an AVRO schema → decoded with the schema into JSON, then `value_view`; STRING → text; none/BYTES → as today
- a decode failure shows the raw payload with the error weak above it

## Out of scope

- Protobuf decoding
- schema versions history

## Acceptance criteria

- [ ] live: a topic with a JSON schema uploaded by the test shows type `JSON` and the definition; its messages show as trees
- [ ] test: an Avro record payload with a known schema decodes to the expected JSON; a corrupt one shows raw + error
- [ ] test: the schema GET passes the read-only gate and happens once per topic per link


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
