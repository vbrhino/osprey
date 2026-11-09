# M-04 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/model/cell.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` (24 passed) are all clean. The file has no `#[allow(..)]`.

## Findings

- `src/model/cell.rs:38,45,52,58,63,71,73` — every date or time cell is formatted with `write!(out, "{}", x.format("…"))`. In chrono 0.4.45, `impl Display for DelayedFormat` (`format/formatting.rs:339-344`) builds a fresh `String`, calls `write_to` into it and then pads it into `out`. That is one heap allocation per formatted piece: two per `datetimeoffset` cell, and one each for the other date and time cells. The strftime pattern is also parsed again on every call. This breaks the acceptance criterion "no intermediate `String`" and the story goal "the hot path never allocates", and date columns are the most common wide columns in a grid. Fix: write the fields directly, for example `write!(out, "{:04}-{:02}-{:02} {:02}:{:02}:{:02}", d.year(), d.month(), d.day(), t.hour(), t.minute(), t.second())`, together with `write_fraction`. The offset can be built from `offset().local_minus_utc()`. A smaller fix is to call `.format(..).write_to(out)`, which removes the allocation but still parses the pattern on each call.
- `src/model/cell.rs:25-31` — `Binary` is the only arm that does its own `Some`/`None` → bool `match`. Every other arm leaves that to a helper (`write_displayed`, `write_guid`, `write_chrono`). Changing `write_binary` to take `Option<&[u8]>` and return `bool`, the same shape as `write_guid`, makes all the arms read alike. This is minor.

## Outside this facet (for the functional or test reviewers)

- `datetime2` and `time` drop trailing zeros (`write_fraction`) instead of printing the stored scale. So a `datetime2(7)` value of `.1234500` shows as `.12345`, while the acceptance criterion says "fraction digits as stored". No test covers this case.
- `Numeric` with scale 0: tiberius's `Debug` writes `{:0pad$}` with `pad = 0`, which looks like it gives `123.0` rather than `123`. I did not run this, and no test covers it.

VERDICT: rework
KANBAN-DONE M-04
