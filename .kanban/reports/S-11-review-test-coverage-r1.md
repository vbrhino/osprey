# S-11 review — test-coverage (r1)

Scope: CI/release workflows, packaging files, Cargo metadata, icon in `src/main.rs`. Nearly all of it is non-unit-testable. Checks run: actionlint absent; Ruby `YAML.load_file` parses both workflows (ruby yaml ok); `plutil -lint` on Info.plist OK; `assets/icon/icon-256.png` is a valid 256x256 RGBA PNG. I did not run `cargo test`.

Findings:

- src/main.rs:12 — `if let Ok(icon) = from_png_bytes(ICON_PNG)` silently drops the icon if the embedded PNG is bad, and no test asserts it decodes. A corrupted or replaced `icon-256.png` would ship an iconless window with every check green. Fix: a `#[test]` in main.rs (or a lib helper) asserting `eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon-256.png")).is_ok()` plus the expected 256x256 size. Minor; the file is valid today.

No other actionable findings:
- Workflow and packaging acceptance criteria are verified by the YAML/plist parse checks above and by running the workflows. A unit test would catch no plausible bug there.

VERDICT: accept

KANBAN-DONE S-11
