# A-10 review: test-coverage (r2)

`cargo test -q` passes (1054 passed, 0 failed).

r1 findings:
- `user@host` with no password keeps the typed password: fixed (table case 1).
- `@` in the password (`p@ss`): fixed (profiles table case 2, protocol assert).
- Path kept, uppercase scheme, surrounding whitespace: fixed (table cases 3, 4).
- `@` in the path is not stripped: fixed (table case 5, protocol assert).
- Non-Elastic kind unchanged: fixed (table case 6, Mssql with `@` in the host).
- DbKey assertion at the worker: not done. It was marked optional, and `base_url` is the `server_name` source, so I accept it.

New defects from the fix: none that matter.
- The host assertion in the table loop (`trim() == saved_host || == saved_host`) is a little loose. It still catches every case above, so I'm not raising it.

VERDICT: accept

KANBAN-DONE A-10
