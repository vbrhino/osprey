---
id: Z-03
title: One Tree enum per link
type: backlog
complexity: standard
depends_on: []
---

## Story

As the developer, I want a link's side tree to be one `Tree` enum (Explorer, KeyTree, IndexTree), so that `conn_tree.rs` has no engine branch.

## Scope

- `Link.tree: Tree` with `show`/`apply`/`reset`; `TreeAction::Tree { profile_id, ask }`; split in two cards (struct, actions) to stay small

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `conn_tree.rs` has no engine branch
- [ ] adding a tree action changes only `ui/tree.rs` and one handler
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
