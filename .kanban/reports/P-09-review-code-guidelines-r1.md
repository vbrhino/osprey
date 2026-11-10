# P-09 review — code-guidelines (r1)

Scope: `git diff build...HEAD` = `src/ui/run_gate.rs` (+393). `cargo fmt --check`, `cargo clippy --all-targets -D warnings` clean; 11 `run_gate` tests pass.

## Findings (all minor, none blocking)

- `src/ui/run_gate.rs:122` — `show(&mut self, …)` never mutates; `draw` already takes `&self`. Take `&self` — the `&mut` forces the P-10 caller into a mutable borrow of whatever holds the dialog for no reason (clippy misses it: pub method, `needless_pass_by_ref_mut` is nursery).
- `src/ui/run_gate.rs:56` — `decide(sql, bool, bool, bool)`: three positional bools (`decide(sql, true, true, false)`) are easy to swap at the P-10 call site and the type system won't catch it. Consider a small `Connection { read_only, override_on }` / named struct, or at least keep the order fixed by a doc example. Taste-adjacent; flag for P-10 wiring.
- `src/ui/run_gate.rs:112` — `ConfirmDialog::new(String, String, ConfirmKind, String)`: `sql` and `database` are adjacent `String`s, same swap risk. Taking `kind`/`reason` from the `Gate::Confirm` it is built from would also cut one argument.
- `src/ui/run_gate.rs:327-331` — `text.contains(&X.to_owned())` allocates just to compare; `text.iter().any(|t| t == X)` borrows. Test-only.

No clones on hot paths, no `#[allow]`, no dead code (`sql()`/`kind()` are the P-10 API), `match` used where it fits, `Refused.0` moved not cloned.

VERDICT: accept
KANBAN-DONE P-09
