# W-01 review — test-coverage (r1)

Checked: `scripts/tiberius-patch.sh diff` -> 5 files, +87/-17 (matches AC1). `apply` on a fresh copy of registry 0.13.0 -> clean, `diff -r -x .cargo-ok -x Cargo.lock` vs vendor/tiberius: IDENTICAL (AC2). Proposal exists, names the three changes and their tests; the test names it cites exist in tests/live.rs (AC3).

Findings:

1. scripts/tiberius-patch.sh:43 — `apply` on an already-patched tree is not guarded: `patch` prints "Reversed (or previously applied) patch detected! Assume -R? [y]", defaults to yes non-interactively, REVERSES the patch on all 5 files, then the script prints "applied cleanly" and exits 0. Reproduced (second `apply` on the identical tree). Silent un-patching with a success message; no `--forward`/dry-run check. Real defect in an edge case of the `apply` criterion (it must "report conflicts").
2. scripts/tiberius-patch.sh — no test or self-check at all. Nothing fails if `diff` stops being 5 files/+87/-17, if `apply` stops reproducing vendor/tiberius, or if the pristine lookup breaks (e.g. CARGO_HOME glob, exit 2 path). AC2 was verified by hand only. A small script mode (e.g. `check`: apply onto a copy of pristine and `diff -r` against vendor) or a shell test would make the criterion repeatable.
3. Conflict path untested — the `*.rej` / exit 1 branch was never exercised (no fixture of a drifted tree). The "reports conflicts" half of the scope is unverified.

VERDICT: rework

KANBAN-DONE W-01
