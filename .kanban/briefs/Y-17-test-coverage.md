# Review brief Y-17 — facet: test-coverage

You review ONE facet of card Y-17. You do not fix anything; you do not commit.

## The card
## Story

As a user adding a Redis or ES connection, I want a clearly labelled TLS option with a sensible default, so that a plain server connects.

## Scope

- labels per kind
- defaults per kind for new profiles
- trust-cert only with TLS

## Out of scope

- TLS negotiation

## Acceptance criteria

- [ ] kittest: a new Redis profile shows `TLS` unchecked and no trust-cert box
- [ ] kittest: a new ES profile with host `https://x.example.test` has TLS checked, with `http://` unchecked
- [ ] kittest: a new SQL profile shows `Encrypt connection (TLS)` checked
- [ ] kittest: editing a saved Redis profile with encrypt=true keeps it checked


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-17 review — test-coverage (r1)

Tests pass (`cargo test -q`). Findings:

- src/ui/profiles.rs (`a_new_elasticsearch_profile_follows_the_scheme_until_touched`) — AC2 "TLS checked, `http://` unchecked" is asserted only on `form.profile.cfg.encrypt` after `open`, never on the drawn checkbox. A bug where the checkbox is drawn from something else (or the label `TLS` is missing for Elastic) passes. Draw a frame and assert the `TLS` label for Elastic too. Why: the AC is about what the user sees.
- src/ui/profiles.rs:258 (`follow_default_encrypt` on `host.changed()`) — no test types an `https://` host into a new ES profile (or a new Redis profile, or switches ES → http) and sees TLS follow. Only the `open()`-time default is tested. Removing the call at the host edit leaves every test green. Why: the main ES path is a pasted or typed address, not a pre-filled one.
- src/ui/profiles.rs — no test that the trust box shows when TLS is on and hides again when TLS is ticked off (SQL/ES). Only "Redis new: no trust box" and the saved-Redis label list cover it. If the gate is inverted or removed for ES/SQL, nothing fails. Why: "trust-cert only with TLS" is a scope bullet; one direction is tested, on one kind.
- src/ui/profiles.rs (`a_saved_redis_profile_keeps_its_tls`) — asserts only `cfg.encrypt` after `open`; it would pass even if the checkbox rendered unchecked. Also does not cover the saved profile after a kind switch or host edit (`id.is_some()` guard in `follow_default_encrypt`). Assert the drawn state, and edit the host on a saved ES http profile to check encrypt stays.
- Format: the ACs ask for kittest tests; the new tests are shape/unit tests via `frame()`, not kittest. Acceptable only if checkbox state is observable there, which it is not (shapes give text, not checked state). AC1 (`TLS` unchecked on a new Redis profile) is verified through the field, not the widget. Prefer one kittest per AC (`get_by_label("TLS")` toggled state) in src/ui/app/tests/.
- src/ui/app/tests/test_connection.rs:244 — now clicks `TLS`, but the profile under test must be one where the label is `TLS` or `Encrypt connection (TLS)` by kind; the exact `get_by_label("TLS")` only works for Redis/ES. Fine if the profile is Redis/ES; confirm it is, otherwise the test is vacuous or fails on SQL (it passes now, so OK).
- No test that the hover texts or that unticking TLS leaves a stale `trust_cert=true` in the saved config. Minor.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
