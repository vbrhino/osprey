# P-29 review — test-coverage, round 2

fmt, clippy, tests: green (398 passed).

## Round-1 findings

1. Example/hint overlap — fixed: hint is now "the program, then its arguments"; `claude -p` only matches the Examples row. Note asserted by its four facts.
2. Trailing backslash Err — fixed (`claude -p \` asserted).
3. Empty string Err — fixed (`""` and `"   "`).
4. Empty quoted arg / glued quotes — fixed (`-p ""` -> `["-p",""]`, `'a'"b c"d` -> `ab cd`).
5. `quoted` round trip — fixed (space, `"`, `\`, `'` asserted on exact command line and Save).
6. Cancel, Delete disabled for unsaved — fixed (both tested; New-form Delete would set `confirm_delete` if enabled).
7. Weak no-press test — removed.
8. Checkboxes — fixed: clicked via labels, Save carries `local`/`is_default`.

No new defects from the changes (the `split_command` refactor is covered by the empty/non-empty tests).

VERDICT: accept

KANBAN-DONE P-29
