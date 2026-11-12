# T-02 review — test-coverage (r3)

Re-check of r2 finding 4 (only open item):

- Fixed — `Scenario.gate_p95` added; `is_over` gates `complete_20k` on `p95_ms` (examples/perf_core.rs:209). New test `complete_20k_is_gated_on_p95` fails if the gate falls back to the median (median 0.5 / p95 1.6 → over; p95 1.5 boundary → not over). Other scenarios keep the median gate; their existing test still covers that.

No new defects from the fix. Examples' unit tests pass.

VERDICT: accept

KANBAN-DONE T-02
