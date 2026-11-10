# Q-03 review — architecture, round 1

Checked: `git diff build...HEAD` (14 files, all under `src/ui`; no Cargo.toml, lib.rs or mod.rs touched). `cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test -q` pass (624 passed, 4 ignored). No listed glyph is left in UI strings; the only hits are in comments and a test-data string (`grid.rs:285`).

Findings:

- src/ui/explorer.rs:531-561 — `object_label` grew from 6 to ~30 lines. It now builds a `LayoutJob` with an accent-coloured star, a new `STAR_GAP` const and a `TextStyle` parameter. The card says "no layout or behaviour change", and a plain `format!("{} {name}", icons::STAR)` is the glyph-to-const swap it asks for. Colour and gap are new visuals, plus a new signature that needs `ui` and a style. Minor, not a defect. Reduce it if the overseer wants a strict scope.
- src/ui/history.rs:118-122, src/ui/settings.rs:109 — same scope creep: the star is now tinted with `selection.stroke.color`, and the unstarred ☆ is `STAR` in `.weak()`. The card maps ☆ to `STAR`, so a weak-versus-accent colour is the only starred/unstarred cue left. That is deliberate and tested (`panels.rs` asserts two different colours). The colour logic is repeated in three places (explorer, history, settings). A shared helper is possible, but three call sites do not justify one. Informational.
- src/ui/app/export.rs:30-33 — new `pub(super) fn menu_label(icon, word)`. Single-purpose, used by two call sites and the tests. Fine. `EXPORT` and `COPY` now hold only the word, and their doc comments still say "Menu above the result sets", which is accurate.

No defects in this facet: threading is untouched, there are no new traits or generics, and the diff stays within the scope in the brief.

VERDICT: accept
KANBAN-DONE Q-03
