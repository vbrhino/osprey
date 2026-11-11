---
id: Z-10
title: UAT: Elasticsearch scenario and a readable report
type: backlog
complexity: standard
depends_on: []
---

## Story

As the owner, I want an ES scenario and one page with every scenario, its steps and screenshots, so that I review a run in a minute.

## Scope

- scenario: open `shop-orders`, read-only refuses `DELETE /shop-orders`; `target/uat/report.html` (dark) listing scenarios, steps, pass/fail, screenshots

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] the report opens in a browser and shows every step's screenshot
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
