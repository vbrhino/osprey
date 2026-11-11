# S-10 review — architecture, round 3

No commit since round 2 (HEAD 97ca0b4); nothing changed.

- **NOT fixed** — src/ui/password_prompt.rs:38 — `egui::Modal::new(egui::Id::unique(MODAL))` still mints a new id every frame; the const doc ("so its state survives across frames") is false and egui memory gains an entry per frame while the prompt is open. Replace with `egui::Id::new(MODAL)`.

All other round-1 findings stay fixed.

VERDICT: rework
KANBAN-DONE S-10
