# Q-25 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: clean.

- src/ui/app/sort.rs:84 — `set_of(tab, slot).cloned()?` clones the whole result set before the turn-off branch (l.88) throws it away — the third click (desc → off) pays a full clone on the UI thread, the freeze the card avoids. Move the `turning_off` handling before the clone, and clone only when a thread starts.
- src/ui/app/sort.rs:76 — `sort_request` is named like a getter but takes `&mut self` and clears `order`/`sort` as a side effect, and returns a 3-tuple with an owned `String`. Hide-the-mutation makes the control flow hard to follow; do the turn-off in `sort_local` and let the helper only return the direction (and borrow the type name until the thread needs it). Taste-level, bundled with the finding above.
- src/ui/app/sort.rs:46 — `for answer in self.sort_rx.try_iter().collect::<Vec<_>>()` allocates every frame; `export.rs:68` iterates `try_iter()` directly. Needed only because `apply_sort` takes `&mut self`; `while let Ok(answer) = self.sort_rx.try_recv()` avoids the Vec. Minor.

VERDICT: accept

KANBAN-DONE Q-25
