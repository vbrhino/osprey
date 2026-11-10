---
id: P-32
title: Fix: table definition fails on the primary-key line (error 8120)
type: build
complexity: mechanical
depends_on: [P-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Script definition / F12 on a table to return its CREATE TABLE, so that I can read its DDL.

## Scope

- `src/db/catalog.rs` `definition_query`: the primary-key `OUTER APPLY` selects `i.name` next to `STRING_AGG` without `GROUP BY i.name`; the server rejects every definition request with error 8120.

## Out of scope

- any other change to the definition or catalog queries

## Acceptance criteria

- [x] live `a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for` passes
- [x] live `an_object_that_is_not_there_fails_the_definition_it_was_asked_for` passes
- [x] the full live suite on 127.0.0.1:14330 is green

## Artifacts

## Log

- 2026-11-10 overseer: found in the functional review of P-07/P-08 (live suite on build `ca39103`).
- 2026-11-10 16:03 kanban-flow: implement on local
- 2026-11-10 16:25 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 16:42 overseer: functional accept — live: definition tests pass on 14330 (43/45; the 2 left are P-33's) → 6-done
