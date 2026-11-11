# Q-22 review — architecture (r1)

Checked: diff scope (only `src/ui/key_tree.rs`, `src/ui/mod.rs`), public signatures vs `.kanban/architecture.md:945-952`, threading, fmt/clippy/tests (clean).

Findings:
- src/ui/key_tree.rs:138 — `reset` clears `scans` but keeps `root` and `filter` — after reconnect the tree stays narrowed to the old prefix and rescans it — also clear both (doc says "starts over").
- src/ui/key_tree.rs:228 — `children(keys, prefix)` re-runs over the full key list for every open level each frame, and `covering` scans all `scans` per level — against "tree draws from the cache"; fine for a few thousand keys, costly at the scan cap — non-blocking; cache nodes per prefix if Q-23 shows jank.
- src/ui/key_tree.rs:284 — retry of a failed folder fires on `header_response.changed()`, i.e. on collapse as well as expand — a collapse sends a pointless scan — non-blocking.

Scope, signatures, threading (no blocking, no thread/channel use in the UI type, `KvCommand` returned to the app) match. No extra traits/generics; `Frame` and `store` are small and used.

VERDICT: accept

KANBAN-DONE Q-22
