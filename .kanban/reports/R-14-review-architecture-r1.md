# R-14 review — architecture, round 1

Checked: `git diff build...HEAD` = `src/es/mod.rs` (+1 line `pub mod readonly;`) and `src/es/readonly.rs`. fmt, clippy `-D warnings` and tests pass (46 readonly tests green).

- Scope: only the two files the card and architecture.md (line 218-219) name; no Cargo.toml, lib.rs or other module touched.
- Signature: `pub fn check_read_only(req: &EsRequest) -> Result<(), crate::sql::readonly::Refused>` matches architecture.md:1101 exactly. `Refused` is reused, no new error type.
- Threading: pure function, no threads, channels or I/O. Nothing to violate.
- Allow lists: READ_ANY, READ_BY_GET_OR_HEAD and READ_FAMILY match architecture.md:1003-1015 entry for entry; refused lists covered by fall-through (fail closed) plus the scroll and `..` guards.
- Over-engineering: none. Private helpers only, no traits or generics.

Findings (non-blocking):

- `src/es/readonly.rs:116` (`method_name`) and the test helper `name` at the tests module duplicate the same match. Cosmetic; a `Method::as_str` in console.rs would serve both but is outside this card's scope, so leave for a later card.

VERDICT: accept

KANBAN-DONE R-14
