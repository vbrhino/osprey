# F-02 review — code-guidelines (r2)

fmt, clippy -D warnings and cargo test pass.

r1 findings:
- missing-indexes column assertion conditional — fixed: test now seeds a miss in a scratch database, retries, and asserts unconditionally (`mine.expect`, columns, create_index order).
- over-wide comment above locks test — fixed: rewrapped.
- PK `find(..) == None` chain — fixed: `find(..).expect("the primary key")` + `assert_eq!(unused, "0")`.

New defects from the fixes: none. (tests/live.rs ~2917: one `format!` string literal exceeds 100 cols; rustfmt cannot wrap it; taste only.)

VERDICT: accept

KANBAN-DONE F-02
