---
id: Y-34
title: Pulsar topic tree
type: build
complexity: standard
depends_on: [Y-33]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a CE developer, I want to see tenants, namespaces, topics, partitions and subscriptions with their backlog in the left tree, so that I find a topic and see who reads it.

## Scope

- `TreeKind::Topics`: tenant → namespace → topic (partitioned: `N parts`) → subscriptions (`backlog N · consumers M`)
- the tenant/namespace filter of the profile narrows the tree; the tree filter box filters topic names
- topic context menu: `Browse messages` (Y-35), `Stats` (Y-36), `Copy name`

## Out of scope

- message browsing and stats themselves

## Acceptance criteria

- [x] live: with topics `persistent://public/default/orders` (3 partitions) and `.../audit` with subscription `s1` created by the test via the broker's own REST in the test setup (not via Osprey), the tree shows `public › default › orders 3 parts` and `audit › s1 backlog n · consumers 0`
- [x] kittest: a namespace answer of 2 000 topics stays virtualised (fixed rows) and the filter narrows it
- [x] test: every request the tree builds passes the gate; none carries `checkAllowAutoCreation`
- [x] kittest: the profile row of a Pulsar connection shows the BROADCAST glyph (Y-19)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-34.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-34-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "service account route dan maar voor pulsar" after Z-02 (`~/Agent/ce/mssql-ui/pulsar-analysis.md`: admin REST v2 over ureq, OAuth2 client_credentials, allow list).
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 23:53 kanban-flow: implement on local
- 2026-11-17 00:20 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 00:40 overseer: functional accept — functional accept: topic tree tenant > namespace > topic (partitioned as one row with parts) > subscriptions with summed backlog and consumers, profile scope as root, filter, virtualised 2 000-topic namespace, every request through the gate without query; live 8 green, 1809 unit green; BROADCAST on the profile row (conn_tree test). → 6-done
