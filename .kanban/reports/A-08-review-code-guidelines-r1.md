# A-08 review: code-guidelines (r1)

fmt, clippy `-D warnings` and tests: clean. No `#[allow]` added.

Findings (minor, no defects):
- src/store/settings.rs:~25 — `confirm_writes` only forwards to private `setting`; two names for one query. Make `setting` the one method or inline it — less indirection.
- src/ui/app/script_pieces.rs:~88 — test helper leaks with `Box::leak` to get `&'static str`. Compare against `(String, String)` (`.to_owned()` in expected values) instead.
- src/ui/app/script_pieces.rs:~76 — `unquote` allocates two `format!`/`to_string` strings per call. Use `quoted[1..len-1].replace([close, close].iter().collect::<String>()…)` or match on `close` with literal `"]]"`/`"\"\""`. Cold path; taste.
- src/ui/app/run.rs:~90 — `confirm_writes_of` repeats the stored-else-environment-default logic of `load_confirm_writes`; the two can drift. Acceptable now; worth a shared helper later.
- src/ui/app/run.rs:~210 — `current` is computed eagerly but used only in the tokenise-fail/no-pieces fallbacks. Cheap; could be lazy.

Note (acceptance criterion): history and favourites stay server-keyed; this diff does not touch them.

VERDICT: accept
KANBAN-DONE A-08
