# T-03 review — test-coverage (round 1)

`cargo test --example uat_report`: 1 test, passes. Only that one test exists.

Findings:

- examples/uat_report.rs:136 — no test for a passed scenario — AC1 "lists every scenario in order" and the `passed` branch (`pass` class, "passed" label, no `last` marker on the final shot) are never asserted. An inverted `Some(true)`/`Some(false)` mapping, or a `last` marker on a passing scenario, would pass the suite unnoticed: the existing test asserts only `html.contains("failed")`.
- examples/uat_report.rs:136 — no test for several scenarios in one log — AC1 "every scenario". Interleaved or consecutive scenarios, and the summary count ("N scenarios, M not passed"), are untested. A `parse` that merges or drops scenarios would not fail.
- examples/uat_report.rs:60 — no test for a scenario without a `passed` line (killed or aborted run → `None`, "no result", counted as not passed, last shot marked) — the crash case is the one the owner most needs to see. Likewise no test for a failed scenario with zero steps (no panic, no `last`).
- examples/uat_report.rs:136 — AC3 only half-asserted — `!html.contains("http")` catches external URLs, but nothing asserts the dark ground (`color-scheme:dark` / `#0A0F1F`) or that `src` stays relative when the log holds a `\`-path. Dropping the dark styling would pass.
- examples/uat_report.rs:136 — the single test bundles five behaviours (rerun-replace, order, failed mark, last marker, escaping); a failure names none of them. `html.find(..) < html.find(..)` on `Option` also passes when both are `None`, but the preceding `contains` asserts cover that. Low severity: split it.
- tests/uat/support.rs:130,142 — `log_line` and `relative` (strip_prefix + backslash normalisation → the "relative image paths" half of AC3) have no test. A wrong prefix would write absolute paths into the log, breaking the `file://` page; only a manual run shows it. `relative` is a pure helper, so it is not exempt.
- tests/uat/support.rs:455 — `Drop for Uat` (pass/fail via `std::thread::panicking()`, the core of AC2) is untested. Nothing proves a panicking scenario logs `passed:false` or that `start`/`step`/`passed` lines land in order. The parser test uses a hand-written log, so a drift between the writer's JSON keys and the reader's keys (`scenario`, `step`, `file`, `passed`, `start`) would pass every test. No round-trip test links writer and reader.
- tests/uat/support.rs:180 — `steps.jsonl` is append-only and never truncated at run start. The `start` line fixes same-name reruns, but a scenario deleted or renamed since an earlier run stays in the report forever. The report lists scenarios that no longer exist; nothing tests or documents this.

VERDICT: rework

KANBAN-DONE T-03
