# Review brief A-08 — facet: test-coverage

You review ONE facet of card A-08. You do not fix anything; you do not commit.

## The card
## Story

As a user with dev and prod containers that share a server name, I want confirm-before-write per profile, so that switching it off on dev never switches it off on prod.

## Scope

- `db_settings` keyed by (profile_id, database) with migration; for Acceptance/Production the effective value is stored OR the environment default
- confirm is judged on the database each statement runs in (after `USE`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: two profiles with the same ServerName do not share the setting
- [ ] test: `USE other; DELETE …` uses `other`'s setting
- [ ] history and favourites may stay server-keyed (note it in the report)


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

# A-08 review — test-coverage (r1)

cargo test -q: green.

Criteria: (1) two profiles same ServerName → `gate.rs:610` `two_profiles_with_the_same_server_name_do_not_share_confirm_writes` + store test; (2) `USE other; DELETE` → `gate.rs:650`. Both present and would fail on the old behaviour. Third criterion (history/favourites stay server-keyed): no code touched them; note it in the report.

## Findings

- src/ui/app/tests/gate.rs:650 — `USE other; DELETE` test only runs on a Dev profile where `other` has a stored row. The new `confirm_writes_of` fallback (`Some(Ok(None)|Err) => self.sensitive(profile_id)`) is untested: no test that on a Production/Acceptance profile an unvisited, never-stored `USE other; DELETE` asks (card scope: "stored OR the environment default"). Return `false` there and every test stays green; a write to an unvisited prod database then runs unconfirmed.
- src/ui/app/run.rs:`gate_for` loop — no gate-level test of a mixed script. Missing: (a) write on the starting database with confirm on, then `USE off_db` → must still ask; (b) `USE on_db` first, then a read-only `SELECT` → must not ask. Both break if the loop returns `first`/last piece instead of "first Confirm wins", or if pieces are mis-attributed. Only the first-statement-is-USE shape is tested.
- src/ui/app/run.rs:`confirm_writes_of` — the `link.confirm_writes` cache branch (shown wins over store, case-insensitive name match) has no test. A `USE PROD` against a cached `prod` entry, or cache-vs-store precedence, can regress unseen. Second half of the gate test sets `master` via the cache but `other` only via the store, so the cache path for the USE target is never hit.
- src/ui/app.rs/run.rs plan path (`gate_for` now used for the actual-plan request, replacing the inline `decide`) — no test that an actual-plan request with `USE other; DELETE` is judged on `other`. Behaviour changed in this card, untested.
- src/ui/app/script_pieces.rs:`unquote` — doubled-quote handling (`[a]]b]`, `"a""b"`) and `"quoted"` ident form untested; only `[other]` and bare word are. A wrong target name silently judges the write on a nonexistent database (setting None → env default), so the bug hides.
- src/ui/app/script_pieces.rs tests — missing edges: `USE x;` with trailing semicolon followed by statements (the `index += 1` branch); script that is only `USE x` (empty pieces → fallback `decide(.. current)`); untokenisable script (single piece in context, "for the gate to refuse"); lowercase `use`. Each is a distinct branch with no failing test.
- src/ui/app/script_pieces.rs:`pieces` helper uses `Box::leak` to build `&'static str`s — test noise, leaks per call; compare `String` instead. Minor.
- src/store/db.rs:`a_version_four_file_drops_server_settings_and_keeps_panel_rows` — good, but only covers a profile-less v4 file; no check that a row for profile id 1 can be written after migration (PK/NOT NULL shape). Covered indirectly by the fresh-store tests; not a defect.
- src/ui/app/tests/gate.rs:610 — test uses `Environment::Dev` for both profiles, so it does not exercise `load_confirm_writes` default-storing per profile (two Production profiles sharing a server name must each store their own default). Add one with Production.

## Notes for the report
- History and favourites remain server-keyed (not touched).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
