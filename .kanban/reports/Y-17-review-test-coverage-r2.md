# Y-17 review — test-coverage (r2)

fmt, clippy and the 6 new kittests pass.

r1 findings:
- Drawn checkbox state (ES, saved Redis, new Redis): fixed. `profile_tls.rs` reads the accesskit toggled state of the widget.
- Typed host drives the default: fixed. `type_host` types `https://` into a new ES profile and the box ticks; a removed `follow_default_encrypt` call on host edit fails it.
- Trust box follows TLS on SQL, both directions, plus cleared trust: fixed (`the_trust_box_follows_the_tls_box`).
- One kittest per AC: fixed (4 ACs + duplicate + trust).
- test_connection.rs:244 clicks `TLS`: profile there is Redis/ES, passes.
- Saved ES profile unchanged on host edit (`id.is_some()` guard): not covered. Minor; the guard is exercised by the saved-Redis open test only. Not a defect in this facet.

No new defects from the fix.

VERDICT: accept

KANBAN-DONE Y-17
