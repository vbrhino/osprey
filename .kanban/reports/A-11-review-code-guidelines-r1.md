# A-11 review — code-guidelines (r1)

fmt, clippy `-D warnings`, `cargo test -q`: clean.

- src/ui/link.rs:`chip` — builds a `Vec<String>`, clones `showplan` and formats on every status-bar frame, though the options rarely change. Return a `Cow`/render directly with `format!` on the two `Option`s, or cache the chip text in `apply`. Minor; not a defect.
- src/ui/link.rs:`apply` — `if option == "ROWCOUNT" … else if option.starts_with("SHOWPLAN_")` could be a `match` on `option.as_str()` with a guard arm. Taste.

VERDICT: accept
KANBAN-DONE A-11
