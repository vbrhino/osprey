# P-14 review r3 — test-coverage

fmt, clippy, tests: green (527 passed). Delta: 25eaf73.

## r2 status
- INSERT through `write_export` — fixed: `an_insert_export_names_the_table_in_the_file_it_writes` writes the file for `SELECT * FROM orders` and for no query, asserts `INSERT INTO <table> (`. Each iteration sets `Running` synchronously, so the await waits for the new outcome (no stale-Done race).
- `table_name` edge cases — fixed: dangling dot, trailing FROM, `WITH`, `#tmp`, `AS` alias, FROM in comment and in string are pinned.
- r1 items 8, 9 accepted as low priority; unchanged.

No new defects in the delta.

VERDICT: accept

KANBAN-DONE P-14
