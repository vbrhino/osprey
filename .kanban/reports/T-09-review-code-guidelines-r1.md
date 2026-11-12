# T-09 review — code-guidelines, round 1

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean. No `#[allow]` added. I did not run `cargo test`.

Findings (minor, none blocking):
- examples/perf_frames.rs (`app_stream`, final check) — `format!("{}", chunk_rows * frames)` is rebuilt inside the `any` closure for every visible label — hoist it into a `let needle = (chunk_rows * frames).to_string();` before the loop. Cold path (once per run), so taste only.
- examples/perf_frames.rs (`app_chunk`) — one-line wrapper over `wide_set(rows, APP_COLUMNS)`, used twice — could call `wide_set` directly. Taste.

No defects: no dead code, no needless clones on the timed path (the `chunk.clone()` in `serve` runs before the timer starts and `Event::Rows` needs an owned set). `with_spawners` is a thin `#[doc(hidden)]` wrapper as the card specified.

VERDICT: accept
KANBAN-DONE T-09
