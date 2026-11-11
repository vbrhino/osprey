# Q-18 review r1 — test-coverage

Suite green (702 passed). All four acceptance criteria have a failing-capable test. Gaps below are in edge behaviour of code that `quote_arg` or the parser emits/accepts.

Findings:

- src/kv/command.rs:258-277 — round-trip list lacks `\u{8}` and `\u{7}` — `quote_arg` emits `\b`/`\a` (l.41-42) and `escape_of` reads them (l.148-149); no test hits either pair, so breaking one side (e.g. `b`→`0x07`) passes. Add `"\u{8}\u{7}"` (and optionally `"\u{1f}"`/`"\u{7f}"`) to the list.
- src/kv/command.rs:196-200 — hex escapes tested lowercase only — `hex_digit` `A-F` arm (l.137) is unexercised; dropping it passes. `\xC3\xA9` uppercase (redis-cli accepts) should be asserted.
- src/kv/command.rs:196-200 — truncated `\x` untested (`"a\x4"`, `"a\x"`) — `hex_escape` returns None on a missing second digit/end; a bug advancing 4 bytes unconditionally would over-read or panic and nothing catches it. Add one case, expected literal `x4`/`x`.
- src/kv/command.rs:185-191 — unknown escape in double quotes (`\q` → `q`, `\'` → `'`) and `\r` parse side only indirectly covered — `escape_of` `Some(other)` branch is untested. Add one assertion.

VERDICT: accept
KANBAN-DONE Q-18
