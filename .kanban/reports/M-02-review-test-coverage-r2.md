# M-02 review — test-coverage r2

Scope: the r1 findings and the fix commit `74ea13a` (`git diff a530a44..HEAD -- src`). I was not allowed to run anything this round, so each mutant below was traced by reading the code.

| r1 finding | Fix | Behaviour that was removed | Fixed test now |
|---|---|---|---|
| CRLF test can't fail (`batch.rs:192`) | Uses a multi-line batch: `"SELECT 1\r\nFROM t\r\nGO\r\nSELECT 2"` → `["SELECT 1\nFROM t", "SELECT 2"]` | `\r\n` handling | Gives `"SELECT 1\r\nFROM t"`, so it fails. In r1 I ran this same input against this mutant and it failed. |
| Line-comment state untested (`batch.rs:185`) | The comment text now has `don't` | `--` comment state | The `'` opens a string and the GO line no longer splits, so it fails. Removing the reset at the newline also fails it. |
| `]]` escape untested (`batch.rs:179`) | The script is now `[a]]\nGO\nb]` | `]]` escape | The second `]` falls to Normal and the GO line splits, so it fails. |

New defects: none. The `flush` refactor changes no behaviour, and `blank_batches_are_dropped` still covers it.

VERDICT: accept
KANBAN-DONE M-02
