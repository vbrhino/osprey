# Y-17 review — architecture, r1

Scope ok: only `src/ui/profiles.rs` + one label in `test_connection.rs`; no public signature, module, Cargo or threading change. fmt, clippy -D warnings, tests (1590) pass.

Findings:
- src/ui/profiles.rs:127-129 — `ProfileForm::new` overwrites `cfg.encrypt` for every `id.is_none()` profile, but `TreeAction::Duplicate` (src/ui/app/connection.rs:545-547) also hands in a copy with `id = None`. Duplicating a saved Redis/ES profile with TLS on silently drops TLS; duplicating a SQL profile with encrypt off silently turns it on. The default belongs to the New path only (`new_profile` in connection.rs:683), or the form must tell New from Duplicate. Real defect: a duplicate stops matching its source. No test covers it.
- src/ui/profiles.rs:313-319 — the trust box is only hidden when TLS is off; `trust_cert` keeps its value and is saved. `new_profile` starts with `trust_cert: true`, so a new Redis/ES profile saves `trust_cert=true, encrypt=false`, and ticking TLS then shows "Trust server certificate" already ticked (insecure TLS by default). Card says "trust-cert only with TLS": clear `trust_cert` when TLS is unticked (or default it false for Redis/ES). Minor.

VERDICT: rework
KANBAN-DONE Y-17
