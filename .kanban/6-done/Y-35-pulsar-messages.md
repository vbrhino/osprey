---
id: Y-35
title: Pulsar topic page: messages tab
type: build
complexity: standard
depends_on: [Y-36]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a CE developer, I want to read the last N messages of a topic, or from a time on, and grep their payload, with the payload readable beside the list, so that I see what passed through a topic for an agreement.

## Scope

- Messages sub-tab: `Latest N` / `From <time>` / `Earliest N` (N default 50, max 1 000), `Grep` on the payload, Stop
- list `publish time | key | size` (+ message id weak); the selected message's payload in the value pane (Y-40) with its properties (`X-Pulsar-*` headers as `k=v`) under it
- walks on the worker thread, streamed into the list, cancel flag between calls

## Out of scope

- producing, acking, skipping, subscriptions
- schema-aware decoding (Y-47): raw payload as text/JSON/hex via `value_view`

## Acceptance criteria

- [x] live: after the test publishes 5 JSON messages (test-side ureq), `Latest 3` shows the last three newest first; selecting one shows its JSON as a tree; `Grep agreement-42` keeps only the matching one
- [x] live: `From <time>` resolves the start via `messageid/{ts}` and walks forward
- [x] test: one `examinemessage` (or ledger entry) GET per message, stop honoured between calls, never the peek endpoint
- [x] a payload over 1 MiB is cut with a note; binary shows as hex (from `value_view`)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-35.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-35-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 08:22 kanban-flow: implement on local
- 2026-11-17 10:21 kanban-flow: STOPPED for the overseer: rework round 2 ended without a report
- 2026-11-17 overseer: round 2 stalled 40 min on a model request that never returned (llama.cpp idle); pane closed, flow stopped the card. Resume after flow-y18 with a continue note.
- 2026-11-17 11:01 kanban-flow: implement on local
- 2026-11-17 11:31 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-17 overseer: merge conflict (imports in src/ui/app/panels.rs, Y-41 vs Y-35) resolved by keeping both; verify green; merged as f515585.
- 2026-11-17 11:46 overseer: functional accept — functional accept: Messages sub-tab walks examinemessage/ledger entries one GET each (no peek), Latest/From time/Earliest, Grep, Stop keeps what was read, payload in the value pane; live Pulsar 16 green, 1930 unit green. → 6-done
