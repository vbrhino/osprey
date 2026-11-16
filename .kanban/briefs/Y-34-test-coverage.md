# Review brief Y-34 — facet: test-coverage

You review ONE facet of card Y-34. You do not fix anything; you do not commit.

## The card
## Story

As a CE developer, I want to see tenants, namespaces, topics, partitions and subscriptions with their backlog in the left tree, so that I find a topic and see who reads it.

## Scope

- `TreeKind::Topics`: tenant → namespace → topic (partitioned: `N parts`) → subscriptions (`backlog N · consumers M`)
- the tenant/namespace filter of the profile narrows the tree; the tree filter box filters topic names
- topic context menu: `Browse messages` (Y-35), `Stats` (Y-36), `Copy name`

## Out of scope

- message browsing and stats themselves

## Acceptance criteria

- [ ] live: with topics `persistent://public/default/orders` (3 partitions) and `.../audit` with subscription `s1` created by the test via the broker's own REST in the test setup (not via Osprey), the tree shows `public › default › orders 3 parts` and `audit › s1 backlog n · consumers 0`
- [ ] kittest: a namespace answer of 2 000 topics stays virtualised (fixed rows) and the filter narrows it
- [ ] test: every request the tree builds passes the gate; none carries `checkAllowAutoCreation`
- [ ] kittest: the profile row of a Pulsar connection shows the BROADCAST glyph (Y-19)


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
