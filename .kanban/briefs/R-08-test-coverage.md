# Review brief R-08 — facet: test-coverage

You review ONE facet of card R-08. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want business scenarios that drive the real app like a user does and leave screenshots, so that I can see the product works end to end without clicking it myself.

## Scope

- new `tests/uat/main.rs` (test crate `uat`), `tests/uat/support.rs`, `tests/uat/sql.rs`

## Out of scope

- filter/sort/Redis scenarios (R-09)
- any `src/` change

## Acceptance criteria

- [ ] `support.rs`: `Uat::start(scenario, profiles)` opens a temporary store file (unique dir under `std::env::temp_dir()`, removed on drop), saves the profiles, gives passwords through a `Keychain` whose `password` fn reads a static map filled by `start` (from `MSSQL_TEST_PASSWORD` / `REDIS_TEST_PASSWORD`), never the OS keychain; builds the harness with `App::with_env`
- [ ] `support.rs` helpers: `click(label)`, `right_click(label)`, `type_text(text)`, `key(egui::Key)`, `wait_for(text, timeout)` (steps the harness with short sleeps until a node's label or value contains `text`; panics with the visible texts on timeout), `sees(text) -> bool`, `shot(step)` (renders with wgpu to `target/uat/<scenario>/<nn>-<step>.png`)
- [ ] every scenario is `#[ignore]`, returns early when `MSSQL_TEST_PORT` is unset, and refuses port 1433
- [ ] scenario `browsing_a_table_shows_its_first_thousand_rows`: connect profile `Demo tst` (tst, read-write, `demo_shop`), open `demo_shop` → `sales` → click `orders`; the status shows 1000 rows; a cell of column `status` is visible; screenshots at each step
- [ ] scenario `a_read_only_production_profile_refuses_a_delete`: profile `Demo prod` (prod, read-only): run `DELETE FROM sales.orders WHERE id = 1`; the app shows the read-only refusal and sends nothing; then `SELECT COUNT(*) AS n FROM sales.orders WHERE id = 1` shows `1`
- [ ] the report lists the run of both scenarios green with the seeded containers (run R-05's seeder first) and the screenshot paths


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
