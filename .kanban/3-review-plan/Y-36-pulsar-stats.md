---
id: Y-36
title: Pulsar topic stats view
type: build
complexity: mechanical
depends_on: [Y-35]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a CE developer, I want a topic's rates, backlog, subscriptions, consumers and publishers in one table, so that I see whether a consumer keeps up.

## Scope

- `Stats` from the topic menu opens a tab: one `stats` call shaped as a table (as `es::reply::shape` does for leaves); `Internal stats` button loads `internalStats`

## Out of scope

- charts over time

## Acceptance criteria

- [ ] live: stats of a local topic with one subscription show `msgRateIn`, `backlogSize`, the subscription row with its backlog and consumer count
- [ ] test: the stats request carries no query parameter; `internalStats` only on the button

## Artifacts

- brief (= plan): `.kanban/briefs/Y-36.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-36-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "service account route dan maar voor pulsar" after Z-02 (`~/Agent/ce/mssql-ui/pulsar-analysis.md`: admin REST v2 over ureq, OAuth2 client_credentials, allow list).
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
