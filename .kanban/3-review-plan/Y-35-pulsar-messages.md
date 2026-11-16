---
id: Y-35
title: Pulsar message browser tab
type: build
complexity: standard
depends_on: [Y-34]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a CE developer, I want to read the last N messages of a topic, or the messages from a time on, and grep their payload, so that I see what passed through a topic for an agreement.

## Scope

- tab per topic: `Latest N` / `From <time>` / `Earliest N`, N default 100, max 1 000; `Grep` on the payload; Stop
- grid columns: publish time, message id, key, properties, payload (JSON pretty-printed in the cell viewer)

## Out of scope

- producing, acking, skipping, subscriptions
- decoding Avro/Protobuf schemas (raw bytes as text/hex)

## Acceptance criteria

- [ ] live: after the test publishes 5 JSON messages to a local topic (test-side ureq), `Latest 3` shows the last three, newest first, with publish time, id and payload; `Grep agreement-42` keeps only the matching one
- [ ] live: `From <time>` resolves the start via `messageid/{ts}` and walks forward
- [ ] test: one `examinemessage` (or ledger entry) GET per message, stop honoured between calls, never the peek endpoint
- [ ] a payload over 1 MB is cut with a `…` marker; binary payload shows as hex

## Artifacts

- brief (= plan): `.kanban/briefs/Y-35.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-35-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "service account route dan maar voor pulsar" after Z-02 (`~/Agent/ce/mssql-ui/pulsar-analysis.md`: admin REST v2 over ureq, OAuth2 client_credentials, allow list).
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
