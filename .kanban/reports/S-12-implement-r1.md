# S-12 implement r1

## Changed
- `install.sh` (new, executable): requires `MSSQL_UI_REPO`; macOS arm64/x86_64, Linux x86_64; curl `SHA256SUMS` + archive from `releases/latest/download` (or `MSSQL_UI_BASE_URL`); archive name read from SHA256SUMS; checksum verified; macOS -> `~/Applications/mssql-ui.app` + quarantine removed (said); Linux/WSL -> `~/.local/bin`, `~/.local/share/applications` (Exec rewritten to absolute path), icon in hicolor. No sudo.
- `install.ps1` (new): Windows x86_64, `%LOCALAPPDATA%\Programs\mssql-ui`, Start-menu shortcut, SHA256 checked, no admin.
- `README.md` (new): engines, read-only gate, keychain, install, manual download, WSL, build, test suites + env vars. No client names/real hosts.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1022 unit passed).
- Dry run (macOS arm64, temp HOME, stub zip + SHA256SUMS via `MSSQL_UI_BASE_URL=file://...`):
  - no repo -> `install.sh: set MSSQL_UI_REPO=owner/name (...)`, rc=1
  - ok -> "Checksum verified", "Removed the quarantine attribute ...", "Installed $HOME/Applications/mssql-ui.app", rc=0; app file present in temp HOME
  - tampered archive -> `checksum mismatch ... expected 21a110..., got b30aa0...`, rc=1
  - `bash -n` ok.

## Open
- `shellcheck` not installed here: not run.
- `install.ps1` and the Linux branch not executed (no pwsh/Linux here).
- README uses `OWNER/mssql-ui` placeholder, matching Cargo.toml.

KANBAN-DONE S-12
