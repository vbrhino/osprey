# Review brief Y-09 — facet: test-coverage

You review ONE facet of card Y-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the app not to die on Ctrl+A, and a crash to leave a log, so that problems can be fixed.

## Scope

- panic hook writing crash.log in the data dir
- Ctrl+A in every focus state reproduced under kittest
- cause of any panic fixed

## Out of scope

- keyboard-layout remapping
- a quit shortcut

## Acceptance criteria

- [ ] test: a panic on a thread appends message, location and backtrace to crash.log in the data dir (temp dir in the test)
- [ ] kittest: Ctrl+A in each focus state listed in the brief leaves the app running
- [ ] report names the panic found and its cause, or states that none reproduced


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

# Y-09 review r1 — test-coverage

- src/ui/app/tests/ctrl_a.rs:47 `still_drawing` — asserts only that the "File" label exists. A Ctrl+A that sends `ViewportCommand::Close` (the reported symptom: "app closes") or sets a quit flag leaves the menu drawn in kittest, so 6 of 8 tests would still pass. Only a panic is caught, and none reproduced. Also assert the sent viewport commands/close request after the keys (e.g. `harness.ctx.input(|i| i.viewport().close_requested())` / no `ViewportCommand::Close` in the output), or the app's own quit state.
- src/ui/app/tests/ctrl_a.rs:171,180 profile form / password prompt — assert `is_some()` (form still open) but not `still_drawing`; asymmetric. Ctrl+A in a field of the form that closes only the window would pass. Same fix as above.
- src/main.rs:~150 backtrace assertion `text.contains("stack backtrace") || text.contains("0:")` — "stack backtrace" is never in `Backtrace` Display; `"0:"` matches any timestamp with a 0 before a colon (e.g. `10:05`) or a frame `0:`. Does not prove a backtrace is written (AC: "message, location and backtrace"). Assert on a frame of the test itself, e.g. `a_panic_on_a_thread_is_appended_to_the_crash_log` or `std::thread`, or a `   0:` line start.
- src/main.rs hook test — installs a process-global hook in a test binary that runs tests in parallel; a concurrent panicking test would append to this log or the `take_hook()` reset swallows another hook. Low risk now, but no isolation (no serial guard). Also the "default hook still runs" and "unwritable log dir → no double panic, stderr only" branches are untested (hook panicking inside a panic aborts the process).
- src/main.rs `crash_log_path` — untested: AC says "in the data dir"; nothing checks that the path is the store's data dir (`ProjectDirs("", "", "osprey")` duplicated from the store). Divergence from the store's dir would go unnoticed. Test it against the store's dir function, or reuse that function.
- Ctrl+A focus states: AC says "each focus state listed in the brief"; the brief lists none, so coverage can't be checked against it. Untested plausible states: Ctrl+A with a modal/dialog open (confirm, settings, AI panel), with the results grid header focused, in the tab rename box, and in the connection tree search box.
- Report AC met (names none reproduced) — fine.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
