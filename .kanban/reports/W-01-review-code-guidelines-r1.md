# W-01 review — code-guidelines (r1)

Scope: `scripts/tiberius-patch.sh` (only file in `git diff build...HEAD`; no Rust changed, fmt/clippy n/a).

Checked: `diff` prints 5 files, +87/−17; `apply` on a fresh copy of registry 0.13.0 exits 0 and the result equals `vendor/tiberius`; bad dir exits 2.

Findings:
- scripts/tiberius-patch.sh:41 — `patch` has no `-N`/`--forward`; on an already-patched tree it prints "Reversed (or previously applied) patch detected! Assume -R?", takes the default and un-applies the patch, then reports "applied cleanly" (rc=0). Reproduced. Add `--forward` so a second run reports conflicts/skips instead of silently reverting.
- scripts/tiberius-patch.sh:29 — `trap ... RETURN` inside `patch_text` stays set after the function returns (bash RETURN traps are global without `functrace`); harmless today, but a plain `rm -rf` after the subshell is simpler. Taste only.

VERDICT: accept
KANBAN-DONE W-01
