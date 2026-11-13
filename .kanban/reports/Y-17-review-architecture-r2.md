# Y-17 review — architecture, r2

fmt, clippy -D warnings, tests (1592) pass. Scope still `src/ui/profiles.rs` + tests only.

r1 findings:
- Duplicate overwrote TLS in `ProfileForm::new` — fixed: the override is gone from `new`; default now applies only on kind/host change (`follow_default_encrypt`); `a_duplicate_keeps_the_tls_of_its_source` covers it.
- Hidden trust_cert kept its value — fixed: cleared while TLS is off (profiles.rs:312); `the_trust_box_follows_the_tls_box` covers it.
- The `https://` check no longer panics/allocates (`get(..8)` on a char boundary) — no new defect from the fix.

Non-blocking note (code unchanged since r1, not a r2 blocker): `follow_default_encrypt` still runs for a duplicate (id None, box untouched), so editing the host of a duplicated Redis profile with TLS on resets TLS to the kind default. Park for a later card if wanted.

VERDICT: accept
KANBAN-DONE Y-17
