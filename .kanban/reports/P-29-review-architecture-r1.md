# P-29 review — architecture (round 1)

Scope check: `git diff build...HEAD` touches only `src/ui/settings.rs`. No Cargo.toml, lib.rs or mod.rs change.
Signatures match `architecture.md`: `SettingsAction { Save(AiProvider), Delete(i64) }`, `Settings::new`, `set_providers`, `show(&mut self, &egui::Context, &mut bool) -> Option<SettingsAction>`, `split_command(&str) -> Result<(String, Vec<String>), String>`.
Threading: pure UI code, no channels, no blocking, no DB access. Uses `store::ai::AiProvider` as specified.
Over-engineering: none (no traits/generics; private `Form`, `commit`, `command_line`, `quoted` are each used).

Checks (fresh target dir; the shared `~/.cache/mssql-ui-target` is stale and does not discover the settings tests):
- `cargo clippy --all-targets -- -D warnings`: clean
- `cargo test --lib ui::settings`: 16 passed
- `cargo fmt --check`: clean
- In the shared target dir `ai::runner::tests::every_event_wakes_the_ui` fails; it is outside this card's diff.

Findings: none actionable.

VERDICT: accept
KANBAN-DONE P-29
