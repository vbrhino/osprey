# mssql-ui — architecture

Native SQL Server client. Performance first: stream rows, never block the UI, render only visible rows,
format every cell once.

## Libraries (decided, pinned in `Cargo.toml` by M-01; no card adds a dependency)

| Need | Crate | Why |
|---|---|---|
| TDS driver | `tiberius =0.13.0` (`tds80`, `rustls`, `chrono`, `rust_decimal`, no default features) | mature (Prisma), streaming `QueryStream`, pure Rust TLS |
| async runtime | `tokio 1` (`rt`, `net`, `time`, `sync`) + `tokio-util 0.7` (`compat`) | tiberius is runtime-agnostic; `compat_write()` adapts `TcpStream` |
| stream helpers | `futures-util 0.3` | `TryStreamExt::try_next` on `QueryStream` |
| GUI | `eframe`/`egui`/`egui_extras =0.37.0` | immediate mode, `TableBuilder::body(..).rows(h, n, ..)` renders only visible rows |
| errors | `thiserror 2` | typed errors in library modules |

Rejected: `mssql-client` (one org, first release 2025-12, ~7.5k downloads).
API source of truth is the vendored source, not memory:
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/<crate>-<version>/`.

## Threads and data flow

```
 UI thread (eframe)                         DB thread (std::thread + tokio current_thread runtime)
 ───────────────────                        ──────────────────────────────────────────────────────
 App::update()                              loop { cmd = cmd_rx.recv() ; rt.block_on(handle(cmd)) }
   cmd_tx.send(Command) ───────────────────▶   Connect   → tiberius::Client
   evt_rx.try_recv() loop ◀───────────────── Execute   → split_batches → simple_query → QueryStream
   ResultSet::append(batch)                     rows → write_cell → Batcher → Event::Rows(ResultSet)
   grid draws visible rows only               after every send: notify() (= ctx.request_repaint())
```

- Channels: `std::sync::mpsc`. No `Arc<Mutex<..>>` shared state between threads.
- The UI never awaits; it drains `try_recv()` each frame.
- Cancel / timeouts are deferred (tiberius has no attention signal).

## Module tree (created empty by M-01; each card fills exactly one file)

```
src/
  lib.rs            pub mod sql; pub mod model; pub mod conn; pub mod db; pub mod ui;
  main.rs           eframe::run_native → ui::app::App
  sql/mod.rs        pub mod batch;
  sql/batch.rs      M-02
  model/mod.rs      pub mod result; pub mod cell;
  model/result.rs   M-03
  model/cell.rs     M-04
  conn/mod.rs       pub mod config;
  conn/config.rs    M-05
  db/mod.rs         pub mod protocol; pub mod worker;
  db/protocol.rs    M-06
  db/worker.rs      M-07 (connect), M-08 (execute)
  ui/mod.rs         pub mod grid; pub mod editor; pub mod connect; pub mod session; pub mod app;
  ui/grid.rs        M-09
  ui/editor.rs      M-10
  ui/connect.rs     M-11
  ui/session.rs     M-12
  ui/app.rs         M-13 (also replaces main.rs)
examples/bench_ingest.rs   M-14
tests/live.rs              M-08 (ignored; run with MSSQL_TEST_PASSWORD set, server on localhost:1433, user sa)
```

## Public interfaces (fixed; implement exactly these signatures)

```rust
// sql/batch.rs
/// Splits a script on lines whose only token is `GO` (case-insensitive, surrounding whitespace allowed).
/// `GO` inside '…' strings, [..] identifiers, -- line comments and /* */ block comments does not split.
/// Batches are trimmed; empty batches are dropped.
pub fn split_batches(script: &str) -> Vec<String>;

// model/result.rs — one result set, all cell text in one arena (no per-cell allocation)
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnMeta { pub name: String, pub type_name: String }
#[derive(Debug, thiserror::Error, PartialEq)]
#[error("result set exceeds 4 GiB of cell text")]
pub struct CapacityError;
#[derive(Clone, Debug, Default)]
pub struct ResultSet {
    columns: Vec<ColumnMeta>,
    text: String,     // all cell text, concatenated
    ends: Vec<u32>,   // ends[i] = byte end of cell i in `text`; start = ends[i-1] or 0
    nulls: Vec<u64>,  // bitset, bit i set = cell i is NULL
}
impl ResultSet {
    pub fn new(columns: Vec<ColumnMeta>) -> Self;
    pub fn columns(&self) -> &[ColumnMeta];
    pub fn row_count(&self) -> usize;                       // complete rows only
    /// `write` appends the cell text and returns true, or returns false for NULL (and writes nothing).
    pub fn push_cell(&mut self, write: impl FnOnce(&mut String) -> bool) -> Result<(), CapacityError>;
    pub fn cell(&self, row: usize, col: usize) -> Option<&str>; // None = NULL; panics out of range
    /// Moves all rows of `other` (same column count) to the end of self.
    pub fn append(&mut self, other: ResultSet) -> Result<(), CapacityError>;
    pub fn text_bytes(&self) -> usize;
}

// model/cell.rs
/// Appends the display text of `data` to `out`; returns false for SQL NULL (writes nothing).
pub fn write_cell(data: &tiberius::ColumnData<'_>, out: &mut String) -> bool;

// conn/config.rs
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ConnConfig {
    pub host: String, pub port: u16, pub database: Option<String>,
    pub user: String, pub password: String, pub trust_cert: bool, pub encrypt: bool,
}
impl ConnConfig {
    /// Built with tiberius::Config setters (never via an ADO string: no quoting pitfalls). SQL login only.
    pub fn to_tiberius(&self) -> tiberius::Config;
    pub fn display_name(&self) -> String;                 // "user@host:port/db", or "user@host:port" without db
}

// db/protocol.rs
pub enum Command { Connect(ConnConfig), Execute { query_id: u64, sql: String }, Disconnect, Shutdown }
#[derive(Debug)]
pub enum Event {
    Connected { server: String },
    ConnectFailed { message: String },
    Disconnected,
    ResultStarted { query_id: u64, set_index: usize, columns: Vec<ColumnMeta> },
    Rows { query_id: u64, set_index: usize, rows: ResultSet },
    QueryDone { query_id: u64, elapsed: std::time::Duration, total_rows: u64 },
    QueryFailed { query_id: u64, message: String },
}
/// Collects rows into chunks; a chunk is ready at `max_rows` rows or `max_age` after its first row.
pub struct Batcher { /* private */ }
impl Batcher {
    pub fn new(columns: Vec<ColumnMeta>, max_rows: usize, max_age: std::time::Duration) -> Self;
    pub fn current(&mut self) -> &mut ResultSet;                         // push cells here
    pub fn row_done(&mut self, now: std::time::Instant) -> Option<ResultSet>; // Some = chunk ready
    pub fn flush(&mut self) -> Option<ResultSet>;                         // remaining rows, None if empty
}

// db/worker.rs
pub struct WorkerHandle { pub commands: std::sync::mpsc::Sender<Command>, pub events: std::sync::mpsc::Receiver<Event> }
/// Starts the DB thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> WorkerHandle;

// ui/grid.rs
pub fn column_widths(rs: &ResultSet, sample_rows: usize, char_width: f32, min: f32, max: f32) -> Vec<f32>;
pub fn show_grid(ui: &mut egui::Ui, rs: &ResultSet, widths: &[f32]);

// ui/editor.rs
/// The SQL to run: the selected text if the selection is non-empty, else the whole buffer.
pub fn sql_to_run(text: &str, selection: Option<std::ops::Range<usize>>) -> &str; // char indices
pub struct Editor { pub text: String, /* private: selection */ }
impl Editor { pub fn new() -> Self; pub fn show(&mut self, ui: &mut egui::Ui) -> Option<String>; } // Some(sql) on Ctrl/Cmd+Enter

// ui/connect.rs
pub fn validate(cfg: &ConnConfig) -> Result<(), String>;
pub struct ConnectForm { pub cfg: ConnConfig, pub error: Option<String> }
impl ConnectForm { pub fn new() -> Self; pub fn show(&mut self, ui: &mut egui::Ui) -> Option<ConnConfig>; } // Some on valid submit

// ui/session.rs — pure UI state reducer (no egui), testable without a window
#[derive(Clone, Debug, PartialEq)]
pub enum Status { Idle, Running { rows: u64 }, Done { rows: u64, elapsed: std::time::Duration }, Failed(String) }
#[derive(Default)]
pub struct Session {
    pub server: Option<String>,   // Some(version line) while connected
    pub query_id: u64,            // id of the latest query; events of older queries are ignored
    pub sets: Vec<ResultSet>,     // result sets of the latest query, by set_index
    pub status: Status,           // Default = Idle
    pub connect_error: Option<String>,
}
impl Session {
    pub fn start_query(&mut self) -> u64;   // query_id += 1, sets cleared, status Running{0}; returns the new id
    pub fn is_running(&self) -> bool;
    pub fn apply(&mut self, ev: Event);
}

// ui/app.rs
pub struct App { /* private */ }
impl App { pub fn new(cc: &eframe::CreationContext<'_>) -> Self; }
impl eframe::App for App { /* … */ }
```

## Performance rules

- Cell text is formatted once on the DB thread (`write_cell` into the arena). The UI never formats a cell.
- No per-cell or per-row heap allocation on the hot path (`push_cell` appends to the arena).
- Chunks: `max_rows` 2 000, `max_age` 50 ms (first rows reach the screen fast, big results stay cheap).
- The grid renders only visible rows (`TableBuilder … body(|b| b.rows(h, n, …))`); column widths are computed
  once per result set from a sample, not per frame.
- Targets (M-14): ingest 1 000 000 rows × 10 columns through `Batcher` + `ResultSet::append` in < 1 s
  release; memory ≤ text bytes + 4 B/cell + 1 bit/cell.

## Deferred scope (no card touches this)

Query cancel, timeouts, Windows/Kerberos auth, object explorer, syntax highlighting, CSV export, query
history, saved connections, multiple connections, editing data, result sorting/filtering.
