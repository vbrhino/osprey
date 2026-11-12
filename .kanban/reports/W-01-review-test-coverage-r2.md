# W-01 review — test-coverage (r2)

Re-review of r1 findings against 9385026.

1. Already-patched tree reversed silently — FIXED. `patch --forward`: second `apply` on a patched tree ignores all hunks, writes .rej, prints the conflict message, exit 1; tree stays patched (diff vs vendor/tiberius clean apart from .rej files).
2. No repeatable check — FIXED. New `check` mode (apply onto a pristine copy, `diff -r` vs vendor): "ok", exit 0.
3. Conflict path untested — FIXED by exercise. Drifted copy (query.rs truncated): 1 of 11 hunks fails, .rej written, exit 1.

New defect from the fix: none. Non-blocking note: the patch is generated from vendor/tiberius itself, so `check` cannot fail on a vendor edit (I appended a line to vendor lib.rs: still "ok"); it only guards the pristine source and the patch/diff plumbing. Fine for AC2; do not read it as a vendor-drift guard.

VERDICT: accept

KANBAN-DONE W-01
