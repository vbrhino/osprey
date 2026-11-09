# Review brief M-11 — facet: test-coverage

You review ONE facet of card M-11. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a small form for host, port, database, user and password, so that I can connect without writing a connection string.

## Scope

- `src/ui/connect.rs`: `validate`, `ConnectForm`, tests for `validate`

## Out of scope

- saving connections
- testing the connection from the form

## Acceptance criteria

- [ ] `validate` rejects an empty or whitespace-only host, port 0, and an empty user, each with its own message
- [ ] `validate` accepts an empty password
- [ ] `ConnectForm::new()` defaults: host `localhost`, port 1433, user `sa`, trust_cert and encrypt on
- [ ] the Connect button returns `Some(cfg)` only when `validate` passes, else shows the error in red (checked by the overseer)
- [ ] an empty database field gives `database: None`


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

# M-11 review — test-coverage, round 1

Checked: `git diff build...HEAD` (only `src/ui/connect.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` are clean; 7 tests in `ui::connect` pass.

## Coverage per acceptance criterion

| AC | Test | Fails on a plausible bug? |
|---|---|---|
| blank/whitespace host, port 0, blank user, each with its own message | `a_blank_host_is_rejected`, `port_zero_is_rejected`, `a_blank_user_is_rejected` | yes (missing trim, missing check, swapped message) |
| empty password accepted | `an_empty_password_is_accepted` | yes |
| `new()` defaults | `new_starts_from_the_local_defaults`, `default_builds_the_same_form_as_new` | yes |
| Connect returns `Some` only when valid, error in red | overseer; `no_press_submits_nothing` covers the no-press frame | yes |
| empty database field gives `database: None` | **none** | — |

## Findings

- `src/ui/connect.rs:101` — the AC "an empty database field gives `database: None`" has no test. The mapping (empty or whitespace → `None`, otherwise trimmed `Some`) sits inline in `show`, which is exempt, so nothing would fail if it were dropped (`Some("")` reaching the driver), lost its `trim` (`"  "` → `Some("  ")`), or stopped trimming the kept value. It is pure logic, not drawing: extract it, e.g. `fn database_from(text: &str) -> Option<String>`, and test `""`, `"  "` → `None` and `" db "` → `Some("db")`.
- `src/ui/connect.rs:216` — `egui::__run_test_ui` is egui's hidden doc-test helper. It is not public API, so an egui upgrade can remove or change it and break this test for reasons unrelated to the form. This is minor and does not block on its own; once the database helper is extracted, consider whether `no_press_submits_nothing` is still worth that dependency.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
