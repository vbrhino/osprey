# F-17 review — test-coverage (r1)

Ran `cargo test -q`: green. All three acceptance criteria have a test that fails when the behaviour breaks:
- `?` in a string: `marks_inside_strings_comments_and_quoted_names_are_not_parameters`, `a_script_without_parameters_runs_at_once`.
- Three binds become one statement: `a_hibernate_log_with_three_binds_becomes_one_statement`.
- NULL and dates typed, gate on the final text: `values_are_quoted_and_null_and_dates_are_typed`, `the_gate_judges_the_filled_in_text`.

Findings (none block an AC):

1. src/ui/app.rs:829-830, src/ui/editor.rs:360,461 — editor wiring untested. Tests call `run_with_parameters` / `open_binds_prompt` directly. Reverting `EditorAction::Run` to `self.run`, or dropping the `Paste with binds` button or its `PasteWithBinds` return, fails no test. `PASTE_WITH_BINDS` is never used in a test. Add one editor/app test that clicks the button (MSSQL kind) and asserts `PasteWithBinds` / the open prompt; add one that goes through `EditorAction::Run`.
2. src/ui/app/params.rs:57 — the `Kind::Mssql` gate is untested. A non-MSSQL tab (Redis/ES) with `?` or `:x` must run without a prompt; breaking the check would prompt on Redis commands.
3. src/sql/params.rs:229 (`is_date`) — accepts `2026-02-31` (day 1..=31). "Dates typed correctly" only tests `2026-13-45`. The edge is neither pinned nor handled: either test the intended behaviour, or document that it falls through to the server.
4. src/sql/params.rs `iso_timestamp` — only the ` ` separator with `.5` is tested. `T` separator, no fraction, fraction over 7 digits and bad clock (`25:00:00`) are untested; a regression in the range checks would pass.
5. src/sql/params.rs `typed` — untested branches: `false` -> `0`, `DATE` bind, `NVARCHAR` (`N'`), numeric type with non-numeric value (falls to quoted), `VARCHAR` value `null`/`<null>` (Hibernate 5 form). The BOOLEAN false arm is a plausible typo site.
6. src/sql/params.rs `paste_binds` — untested: binds out of order (`[2]` before `[1]`), a duplicate bind index (`or_insert` keeps first), more binds than marks (silently ignored), a bind value containing `]` (`rfind`), a `?1` ordinal in logged SQL (position-based mapping vs key), the Spring Boot prefix form `org.hibernate.SQL : ...` with SQL on the same line, and a p6spy line with empty effective column (falls back to prepared).
7. src/sql/params.rs `bind` — a parameter without a value staying as-is is documented but untested. The empty-string value (UI default) goes out as `''`; not pinned.
8. src/sql/params.rs `placeholders` `glued_before` — only `::` is covered (the test's `'10:30'` is a string, so the alphanumeric-glue arm is never reached). Add a bare `a:b`-style case or drop the arm.
9. src/ui/app/params.rs:97,134 — Cancel on both windows and the `REMEMBERED` eviction (`clear` at 100) are untested. Cancel dropping the prompt without running is a cheap one-line assertion.
10. src/ui/app/tests/params.rs:24 — `a_script_with_parameters_runs_with_its_values_and_remembers_them` is good, but memory is keyed by exact script text; no test that an edited script starts empty (the intended scoping).

VERDICT: accept
KANBAN-DONE F-17
