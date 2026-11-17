# Review brief Y-47 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
