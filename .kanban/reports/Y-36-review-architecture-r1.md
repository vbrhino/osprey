# Y-36 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` all green (1882 passed).
Scope: no `Cargo.toml`/`lib.rs` change; `ui/mod.rs` gains only `pub mod topic_view` (new file the card names).
Threading holds: stats read runs on the Pulsar thread via `PulsarCommand::Stats`, answer via `Event::PulsarStats` over the existing std mpsc; the UI draws only cached `TopicTab.stats`.

Findings (none blocking):

- src/ui/tabs.rs:569 (`open_topic` doc) — says an existing tab "keeps its sub-tab and its figures", but `open_topic_tab` (src/ui/app/panels.rs) always calls `read_topic_stats`, and `start_query` (tabs.rs ~623) sets `stats = None`. Re-opening an open topic blanks the figures and re-reads. Behaviour fine (one GET per open); the doc sentence is wrong. Fix the comment or skip the re-read.
- src/ui/app/panels.rs `read_topic_stats` — when `blocked`/`refused_while_running` returns early after `open_topic` already created the tab, the tab sits on a spinner with `stats = None` and no read in flight. Re-run via Run recovers; low impact.
- src/ui/app/run.rs:181 — the card's `Refresh` is the strip's Run only; the page has no Refresh control (the results-bar refresh menu is skipped by the early return in `view.rs` and would be auto-refresh, which is out of scope anyway). Acceptable if Y-37's strip Run is the intended Refresh; confirm.
- src/pulsar/tree.rs:~130 — `Subscription` is now shared with `detail()`, which fills it with `..Subscription::default()` (kind and rate_out unused there). Small type reuse smell, not over-engineering; leave.
- src/ui/topic_view.rs `PAGES` — Messages and Schema render placeholders (`no messages read`/`no schema read`); matches the card's out-of-scope list.

No extra traits, generics or abstractions found. The new `Stats` command, `page_request`, `topic_stats` and `TopicTab` are the minimum the card needs.

VERDICT: accept

KANBAN-DONE Y-36
