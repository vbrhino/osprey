---
id: Y-47
title: Pulsar schema tab and schema-aware payloads
type: build
complexity: standard
depends_on: [Y-35]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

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

- [x] live: a topic with a JSON schema uploaded by the test shows type `JSON` and the definition; its messages show as trees
- [x] test: an Avro record payload with a known schema decodes to the expected JSON; a corrupt one shows raw + error
- [x] test: the schema GET passes the read-only gate and happens once per topic per link

## Artifacts

- brief (= plan): `.kanban/briefs/Y-47.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-47-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 14:26 kanban-flow: implement on local
- 2026-11-17 14:45 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 14:46 overseer: functional accept — functional accept: Schema sub-tab (one schema GET per topic per link, through the gate), payloads decoded by the schema (JSON, Avro via apache-avro =0.23.0, string), raw + error on a bad decode; apache-avro brings no TLS crate and no duplicate digest family (cargo tree -d clean); live Pulsar 18 green, 2004 unit green. → 6-done
