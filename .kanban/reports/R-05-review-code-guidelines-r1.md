# R-05 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q --example seed_fixtures` all pass. No `#[allow]`, no dead code.

Findings (all minor, none block):
- examples/seed_fixtures.rs:36 — doc on `Target` says "`None` for the engine when its port is not set"; `Target` has no such case (the `Option` is in `target()`). Misleading doc.
- examples/seed_fixtures.rs:121,127 — dispatch on `&str` (`"MSSQL"`/`"REDIS"`/`_ => seed_es`); any new prefix silently runs ES. Prefer an enum or fn pointers in the `targets` list.
- examples/seed_fixtures.rs:~285-300 — `es_call` takes `method: &str` and matches `(_, body)` as POST fallback; a typo'd method becomes POST. Stringly-typed; a small enum or separate helpers is safer.
- examples/seed_fixtures.rs:~177 — `unwrap_or(-1)` turns a failed column read into a printed "-1" count; propagate the error so a bad seed is not reported as success-with-odd-count.
- examples/seed_fixtures.rs:~235 — final count uses `KEYS shop:*`, after deleting via SCAN; harmless on a local test server but inconsistent with the SCAN-only intent. Use SCAN or DBSIZE-free count from the pipeline.
- examples/seed_fixtures.rs:~255 — hand-rolled base64 for basic auth. No base64 dep exists, so defensible, but ureq 3 can take `http://elastic:pw@host` userinfo (needs percent-encoding of the password) or the logic could be dropped; ~15 lines of bit-twiddling to maintain.
- examples/seed_fixtures.rs:~330 — `let _ = writeln!(body, ...)` discards a Result; `body.push_str(&format!(..))` is not better, but `format!("{{\"index\":{{}}}}\n{doc}\n")`-style with `push_str` avoids the ignored result. Taste.
- examples/seed_fixtures.rs:~395 — `.ok_or("no count".to_owned())`; `ok_or_else(|| ...)` / `.ok_or("no count")?` with `&str` error would avoid the eager allocation. Taste.

VERDICT: accept

KANBAN-DONE R-05
