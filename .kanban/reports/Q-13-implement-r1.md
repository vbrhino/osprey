# Q-13 — implement r1

## What changed

New `Link` holds everything that belongs to one open connection; `App` holds one `Link`.

- `src/ui/link.rs` (new): `Backend { Sql(WorkerHandle) }`, `Link { profile: Option<Profile>, backend,
  session, explorer, favorites, confirm_writes, catalog, catalog_pending, override_on, cancelling }`,
  `Link::events() -> &Receiver<Event>`, `Link::cancel_flag() -> &Arc<AtomicBool>`. No `keys` field,
  no `Backend::Kv` (Q-23). No constructor: the fields are public and `App::with_worker` fills the
  literal, so nothing beyond the architecture's signatures was added.
- `src/ui/mod.rs`: `pub mod link;`.
- `src/ui/app.rs`: `App` loses `worker`, `session`, `explorer`, `favorites`, `confirm_writes`,
  `catalog`, `catalog_pending`, `override_on`, `cancelling`, `connected`; gains `link: Link`.
  `connected` is now `link.profile`. `drain_events` reads the channel through `self.link.events()`;
  `on_exit` sends `Shutdown` through `link.backend`.
- `src/ui/app/{connection,panels,run,view,ai,sort}.rs`: mechanical `self.<field>` →
  `self.link.<field>`; `send` reaches the commands channel through `link.backend`, `request_cancel`
  through `link.cancel_flag()`. No new methods, no behaviour change.
- `src/ui/app/tests/{mod,ai,catalog,connection,gate,panels,plan,run,sort,table_tabs,tabs}.rs`: the
  same reach the fields through `app.link`; `app.worker.cancel` → `app.link.cancel_flag()`, and the
  on_exit test destructures `let Backend::Sql(handle) = &app.link.backend`. `Profile` is now imported
  in `tests/mod.rs` (it was reaching the tests through `app.rs`).

No new tests: the card is a move and its acceptance is "the same tests pass by name and count".

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings, `751 passed; 0 failed; 5 ignored` (lib) + `2 passed` (doc/integration),
43 ignored live tests. Test names and count are identical to the base commit `0a260a1` — verified by
`cargo test -- --list` in a throwaway worktree of that commit and a `diff` (801 lines, no difference).

## Commit

`0e734de Q-13: move the per-connection state of App into ui::link::Link` on `kanban/Q-13`, not pushed.

## Open

- `drain_events` had to stop holding the receiver across the loop body: `while let Ok(event) =
  self.link.events().try_recv()` compiles (the borrow ends before the body), so the pump is unchanged
  — no event is deferred to a later frame.
- `Link` is constructed inline in `App::with_worker`; Q-15 will want a way to build one per profile.
- Nothing else on the board touched; `Backend::Kv`, `keys` and `KeyTree` are left to Q-21/Q-23.

KANBAN-DONE Q-13
