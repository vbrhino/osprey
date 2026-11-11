# mssql-ui

Desktop client for SQL Server, Elasticsearch and Redis. One native window (egui), no browser, no runtime.

## Engines

| Engine | Connects with | Read-only gate |
|---|---|---|
| SQL Server | TDS over rustls | SQL parser check, plus a rollback backstop |
| Redis | `redis://` / `rediss://` (TLS) | allow list of commands |
| Elasticsearch | HTTP(S), basic auth or API key | allow list of (method, endpoint) |

- A profile can be marked read-only. The gate runs on the worker, per command, before anything is sent.
- Passwords live in the OS keychain (macOS Keychain, Windows Credential Manager, Secret Service on Linux), never in the profile store.
- Profiles are stored in a local SQLite file under the user's data directory.

## Install

Releases carry archives for macOS (arm64, x86_64), Linux (x86_64) and Windows (x86_64), plus `SHA256SUMS`.
Both scripts download the latest release, verify the checksum, and install for the current user only (no sudo, no admin).

macOS, Linux, WSL:

```sh
curl -fsSL https://raw.githubusercontent.com/OWNER/mssql-ui/main/install.sh | MSSQL_UI_REPO=OWNER/mssql-ui bash
```

| OS | Installs to |
|---|---|
| macOS | `~/Applications/mssql-ui.app`; the quarantine attribute is removed (the app is not notarized) |
| Linux, WSL | `~/.local/bin/mssql-ui`, `~/.local/share/applications/mssql-ui.desktop`, icon under `~/.local/share/icons` |

Windows (PowerShell):

```powershell
$env:MSSQL_UI_REPO = "OWNER/mssql-ui"
iwr -UseBasicParsing https://raw.githubusercontent.com/OWNER/mssql-ui/main/install.ps1 | iex
```

Installs to `%LOCALAPPDATA%\Programs\mssql-ui` with a Start-menu shortcut. If the execution policy blocks the script, save it and run `powershell -ExecutionPolicy Bypass -File install.ps1`.

`MSSQL_UI_BASE_URL` points either script at another directory holding the archive and `SHA256SUMS`.

### Manual download

1. Download the archive for your platform and `SHA256SUMS` from the latest release.
2. Check it: `sha256sum -c --ignore-missing SHA256SUMS` (macOS: `shasum -a 256 -c --ignore-missing SHA256SUMS`; Windows: `Get-FileHash`).
3. Unpack. macOS: move `mssql-ui.app` to `~/Applications` and run `xattr -dr com.apple.quarantine ~/Applications/mssql-ui.app`. Linux: copy `mssql-ui` somewhere on `PATH`. Windows: run `mssql-ui.exe`.

## WSL

- Windows 11 and current Windows 10 run Linux GUI apps through WSLg; run `mssql-ui` from the WSL shell and the window appears on the Windows desktop.
- WSL has no keychain by default. Saving a password needs a Secret Service provider on the session D-Bus (for example `gnome-keyring` started in the session). Without one, enter the password per session; it is kept in memory only.
- The Linux build needs the packages listed under "Build from source" at run time as well: `libxkbcommon`, `libwayland`, `libGL`, `libdbus`.
- On a locked-down laptop where WSL is unavailable, use the native Windows install.

## Build from source

Rust stable (edition 2024).

Linux packages (Debian/Ubuntu):

```sh
sudo apt-get install -y libxkbcommon-dev libwayland-dev libgl1-mesa-dev libdbus-1-dev pkg-config
```

```sh
cargo build --release
./target/release/mssql-ui
```

## Tests

| Suite | Command | Needs |
|---|---|---|
| Unit | `cargo test` | nothing |
| Live | `cargo test --test live -- --ignored` (also `live_redis`, `live_es`) | a scratch server per engine |
| UAT | `cargo test --test uat -- --ignored` | seeded demo data on local scratch servers |
| Performance | `cargo run --release --example perf_core` and `perf_frames` | nothing |

Live and UAT suites write to the servers they are given: point them at scratch servers on loopback, never at a real one.

| Engine | Variables |
|---|---|
| SQL Server (user `sa`) | `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD` |
| Redis | `REDIS_TEST_HOST`, `REDIS_TEST_PORT`, `REDIS_TEST_PASSWORD` |
| Elasticsearch (user `elastic`) | `ES_TEST_HOST`, `ES_TEST_PORT`, `ES_TEST_PASSWORD` |

- Seed the demo data first: `cargo run --example seed_fixtures` (an engine is seeded when its `<ENGINE>_TEST_PORT` is set; non-loopback hosts are refused).
- UAT runs the real app in a headless test window on a temporary store and a keychain stand-in; each step leaves a screenshot under `target/uat/<scenario>/`.
- Performance reports and never gates. `PERF_RUNS` sets runs per scenario, `PERF_ONLY=<name>` runs one scenario, `PERF_OUT=<file>` appends the JSON lines to a file.
