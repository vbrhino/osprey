# mssql-ui — architecture

Native SQL Server client. Performance first: stream rows, never block the UI, render only visible rows,
format every cell once. Safety first on shared servers: saved connections keep their passwords in the OS
keychain, and a read-only connection is gated by the app itself, never by the login's rights.

## Libraries (pinned in `Cargo.toml`; only dependency cards edit it)

| Need | Crate | Why |
|---|---|---|
| TDS driver | `tiberius =0.13.0` (`tds80`, `rustls`, `chrono`, `rust_decimal`, no default features) | mature (Prisma), streaming `QueryStream`, pure Rust TLS |
| async runtime | `tokio 1` (`rt`, `net`, `time`, `sync`) + `tokio-util 0.7` (`compat`) | tiberius is runtime-agnostic; `compat_write()` adapts `TcpStream` |
| stream helpers | `futures-util 0.3` | `TryStreamExt::try_next` on `QueryStream` |
| GUI | `eframe`/`egui`/`egui_extras =0.37.0` | immediate mode, `TableBuilder::body(..).rows(h, n, ..)` renders only visible rows |
| errors | `thiserror 2` | typed errors in library modules |
| secrets | `keyring =4.2.0` (default `v1`: macOS Keychain, Linux Secret Service) | OS-encrypted, unlocked by the login session; no secret in any file |
| local store | `rusqlite =0.41.1` (`bundled`) | profiles, history, favorites in one file; upserts, indexed filters |
| data dir | `directories =6.0.0` | platform data dir (`~/Library/Application Support`, `$XDG_DATA_HOME`) |

Rejected: `mssql-client` (one org, first release 2025-12, ~7.5k downloads); a JSONL history (no upsert, no
indexed filter); a master-password vault (user choice: OS keychain); sync between machines (per machine).
API source of truth is the vendored source, not memory:
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/<crate>-<version>/`.

## Threads and data flow

```
 UI thread (eframe)                          DB thread (std::thread + tokio current_thread runtime)
 ───────────────────                         ──────────────────────────────────────────────────────
 App::update()                               loop { cmd = cmd_rx.recv() ; rt.block_on(handle(cmd)) }
   cmd_tx.send(Command) ────────────────────▶   Connect      → tiberius::Client (+ read_only flag kept)
   evt_rx.try_recv() loop ◀──────────────────   Execute      → [read-only gate] → split_batches → QueryStream
   ResultSet::append(batch)                         rows → write_cell → Batcher → Event::Rows(ResultSet)
   grid draws visible rows only                 Explore      → catalog::children → Event::Explored
   Store (SQLite) + keychain on user actions    UseDatabase  → USE [db]
                                                after Connect / Execute / UseDatabase: context query →
                                                Event::ContextChanged when server or database changed
                                                after every send: notify() (= ctx.request_repaint())
```

- Channels: `std::sync::mpsc`. No `Arc<Mutex<..>>` shared state between threads.
- The UI never awaits a server; it drains `try_recv()` each frame.
- One client, one command at a time: an `Explore` sent during a long query waits in the channel behind it.
- Store and keychain calls run on the UI thread, only on discrete user actions (connect, save, run, star,
  filter change), never per frame. Lists they return are cached in the UI state.
- Cancel / timeouts are deferred (tiberius has no attention signal).

## Read-only connections

A profile with `read_only` (default **on** for a new profile) is enforced on the DB thread, so every path
(editor, history re-run, explorer) passes it:

1. **Gate** `sql::readonly::check_read_only(script)` before anything is sent. Fails closed: anything it does
   not recognise is refused, the whole script, with `QueryFailed { message: "read-only connection: …" }`.
2. **Backstop**: the allowed script runs inside `BEGIN TRANSACTION` … `IF @@TRANCOUNT > 0 ROLLBACK
   TRANSACTION` (separate `simple_query` calls on the same session), so a write the gate missed is undone.

Allowed: `SELECT`, `WITH … SELECT`, `(` select, `DECLARE @v`, `SET @v`, `SET` of session options
(statistics, showplan, nocount, isolation level, …), `PRINT`, `USE`, and `EXEC[UTE]` of the info procs
`sp_help`, `sp_helptext`, `sp_helpindex`, `sp_helpconstraint`, `sp_columns`, `sp_tables`, `sp_who`,
`sp_who2`, `sp_depends`, `sp_helpdb`, `sp_databases`, `sp_stored_procedures`, `sp_fkeys`, `sp_pkeys`,
`sp_statistics`, `sp_server_info`. Refused: everything else, including `INSERT`/`UPDATE`/`DELETE`/`MERGE`,
DDL, `SELECT … INTO`, other procs, `xp_*`, dynamic `EXEC(…)`, `sp_executesql`, `EXECUTE AS`, transactions,
`OPENQUERY`/`OPENROWSET`/`OPENDATASOURCE`, `NEXT VALUE FOR`, `DBCC`, `BACKUP`/`RESTORE`, `BULK`,
`ENABLE`/`DISABLE TRIGGER`, `CHECKPOINT`, Service Broker (`SEND`, `RECEIVE`, `END CONVERSATION`), `SETUSER`,
locking hints (`UPDLOCK`, `XLOCK`, `HOLDLOCK`, `TABLOCK(X)`, `PAGLOCK`, `SERIALIZABLE`) and isolation levels
other than `READ UNCOMMITTED`/`READ COMMITTED`/`SNAPSHOT` (the backstop transaction would hold their locks).
T-SQL needs no `;` between statements: statement starts are checked at batch start and after `;`, and the
deny list applies to every token, which is what guards a batch without `;`.
Catalog queries of the explorer are fixed `SELECT`s from `db::catalog` and bypass the gate.

## Identity of a database

History and favorite tables belong to a database, not to a profile: `DbKey { server_name, database }` as
the server reports them (`SERVERPROPERTY('ServerName')`, `DB_NAME()`), read after connect and after every
command that can change the database. Two profiles (or a tunnel alias) to the same server share history.

## Local store

One SQLite file `<data dir>/mssql-ui/store.sqlite3`, WAL, `PRAGMA user_version` migrations.

| Table | Columns | Key |
|---|---|---|
| `profiles` | `id`, `folder`, `name`, `environment`, `host`, `port`, `database`, `user`, `trust_cert`, `encrypt`, `read_only` | `id` (no password column) |
| `history` | `id`, `server_name`, `database`, `sql`, `first_run`, `last_run` (unix ms), `run_count`, `favorite` | unique `(server_name, database, sql)` |
| `favorite_tables` | `server_name`, `database`, `schema`, `name` | all four |

Passwords: keychain service `mssql-ui`, account `profile-<id>`. `ConnConfig`'s `Debug` prints `***` for a
password, so no panic, log or `{:?}` leaks one.

## Module tree (each card fills exactly one file unless it says otherwise)

```
src/
  lib.rs            pub mod sql; pub mod model; pub mod conn; pub mod db; pub mod store; pub mod ui;
  main.rs           eframe::run_native → ui::app::App
  sql/mod.rs        pub mod batch; pub mod lex; pub mod readonly;
  sql/batch.rs      M-02
  sql/lex.rs        N-04
  sql/readonly.rs   N-05
  model/mod.rs      pub mod result; pub mod cell;
  model/result.rs   M-03
  model/cell.rs     M-04
  conn/mod.rs       pub mod config;
  conn/config.rs    M-05, N-03 (read_only, DbKey, redacted Debug)
  db/mod.rs         pub mod catalog; pub mod protocol; pub mod worker;
  db/catalog.rs     N-06
  db/protocol.rs    M-06, N-07
  db/worker.rs      M-07, M-08, N-08 (gate, context, USE), N-09 (explore)
  store/mod.rs      pub mod db; pub mod profiles; pub mod secrets; pub mod history; pub mod favorites;
  store/db.rs       N-10
  store/profiles.rs N-11
  store/secrets.rs  N-12
  store/history.rs  N-13
  store/favorites.rs N-14
  ui/mod.rs         pub mod grid; pub mod editor; pub mod connect; pub mod session; pub mod profiles;
                    pub mod explorer; pub mod history; pub mod app;
  ui/grid.rs        M-09
  ui/editor.rs      M-10, N-02 (Ctrl+Enter, Run button, set_text)
  ui/connect.rs     M-11 (`validate`; `ConnectForm` removed by N-19)
  ui/session.rs     M-12, N-15 (context)
  ui/profiles.rs    N-17
  ui/explorer.rs    N-16
  ui/history.rs     N-18
  ui/app.rs         M-13, N-19 (profiles, history recording), N-20 (explorer, history panel)
examples/bench_ingest.rs   M-14
tests/live.rs              M-08, M-15, N-08, N-09 (ignored; MSSQL_TEST_HOST/PORT/PASSWORD, user sa)
```

## Public interfaces (fixed; implement exactly these signatures)

```rust
// sql/batch.rs
/// Splits a script on lines whose only token is `GO` (case-insensitive, surrounding whitespace allowed).
/// `GO` inside '…' strings, [..] identifiers, -- line comments and /* */ block comments does not split.
/// Batches are trimmed; empty batches are dropped.
pub fn split_batches(script: &str) -> Vec<String>;

// sql/lex.rs — T-SQL tokens outside comments and whitespace; borrows from the input
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind { Word, QuotedIdent, Variable, String, Number, Semicolon, Punct }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'a> { pub kind: TokenKind, pub text: &'a str }
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LexError {
    #[error("unterminated string")] UnterminatedString,
    #[error("unterminated quoted identifier")] UnterminatedIdent,
    #[error("unterminated block comment")] UnterminatedComment,
}
pub fn tokenize(sql: &str) -> Result<Vec<Token<'_>>, LexError>;

// sql/readonly.rs
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("read-only connection: {0}")]
pub struct Refused(pub String);
/// Ok when every statement of every GO batch of `script` only reads; anything unrecognised is refused.
pub fn check_read_only(script: &str) -> Result<(), Refused>;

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
#[derive(Clone, PartialEq, Default)]          // Debug by hand: password printed as "***"
pub struct ConnConfig {
    pub host: String, pub port: u16, pub database: Option<String>,
    pub user: String, pub password: String, pub trust_cert: bool, pub encrypt: bool,
    pub read_only: bool,
}
impl std::fmt::Debug for ConnConfig { /* … */ }
impl ConnConfig {
    /// Built with tiberius::Config setters (never via an ADO string: no quoting pitfalls). SQL login only.
    pub fn to_tiberius(&self) -> tiberius::Config;
    pub fn display_name(&self) -> String;                 // "user@host:port/db", or "user@host:port" without db
}
/// A database as the server names it: the key of history and favorite tables.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DbKey { pub server_name: String, pub database: String }

// db/catalog.rs — the explorer's catalog queries
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectKind { Table, View, Procedure, Function }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Databases,
    Schemas { database: String },
    Objects { database: String, schema: String, kind: ObjectKind },
    Columns { database: String, schema: String, object: String },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub name: String, pub detail: String }   // detail: column type, database state, else ""
/// `[name]` with every `]` doubled.
pub fn quote_ident(name: &str) -> String;
/// The query listing the children of `node` and its parameters (`@P1`, `@P2`, … in order).
pub fn children_query(node: &Node) -> (String, Vec<String>);
/// Runs `children_query(node)` on `client` and collects one `Item` per row (columns: name, detail).
pub async fn children(client: &mut tiberius::Client<tokio_util::compat::Compat<tokio::net::TcpStream>>, node: &Node)
    -> Result<Vec<Item>, String>;

// db/protocol.rs
pub enum Command {
    Connect(ConnConfig), Execute { query_id: u64, sql: String },
    Explore { request_id: u64, node: Node }, UseDatabase(String),
    Disconnect, Shutdown,
}
#[derive(Debug)]
pub enum Event {
    Connected { server: String },
    ConnectFailed { message: String },
    Disconnected,
    ContextChanged(DbKey),
    ResultStarted { query_id: u64, set_index: usize, columns: Vec<ColumnMeta> },
    Rows { query_id: u64, set_index: usize, rows: ResultSet },
    QueryDone { query_id: u64, elapsed: std::time::Duration, total_rows: u64 },
    QueryFailed { query_id: u64, message: String },
    Explored { request_id: u64, node: Node, items: Vec<Item> },
    ExploreFailed { request_id: u64, node: Node, message: String },
    UseFailed { database: String, message: String },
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

// store/db.rs
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("store: {0}")] Sql(#[from] rusqlite::Error),
    #[error("store: {0}")] Io(#[from] std::io::Error),
    #[error("store: no data directory on this system")] NoDataDir,
}
pub struct Store { /* private: rusqlite::Connection */ }
impl Store {
    pub fn open_default() -> Result<Self, StoreError>;          // <data dir>/mssql-ui/store.sqlite3, dirs created
    pub fn open(path: &std::path::Path) -> Result<Self, StoreError>;
    pub fn open_in_memory() -> Result<Self, StoreError>;
    pub(crate) fn conn(&self) -> &rusqlite::Connection;        // for the sibling store modules
}

// store/profiles.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PartialOrd, Ord, Hash)]
pub enum Environment { #[default] Local, Dev, Test, Acceptance, Production }
impl Environment {
    pub const ALL: [Environment; 5];
    pub fn label(self) -> &'static str;                 // "local", "dev", "tst", "acc", "prod"
    pub fn parse(label: &str) -> Option<Self>;
}
#[derive(Clone, Debug, PartialEq)]
pub struct Profile { pub id: Option<i64>, pub folder: String, pub name: String, pub environment: Environment, pub cfg: ConnConfig }
impl Store {
    pub fn profiles(&self) -> Result<Vec<Profile>, StoreError>;      // by folder, environment, name; passwords empty
    pub fn save_profile(&self, profile: &Profile) -> Result<i64, StoreError>; // insert (id None) or update; never stores the password
    pub fn delete_profile(&self, id: i64) -> Result<(), StoreError>;
}

// store/secrets.rs — OS keychain, service "mssql-ui", account "profile-<id>"
#[derive(Debug, thiserror::Error)]
#[error("keychain: {0}")]
pub struct SecretError(pub String);
pub fn set_password(profile_id: i64, password: &str) -> Result<(), SecretError>;
pub fn password(profile_id: i64) -> Result<Option<String>, SecretError>;   // None = no entry
pub fn delete_password(profile_id: i64) -> Result<(), SecretError>;        // no entry is Ok

// store/history.rs
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry { pub id: i64, pub sql: String, pub last_run: i64, pub run_count: u32, pub favorite: bool }
impl Store {
    pub fn record_query(&self, key: &DbKey, sql: &str, now_ms: i64) -> Result<(), StoreError>;
    /// Favorites first, then newest; `filter` = case-insensitive substring of the SQL ("" = all).
    pub fn history(&self, key: &DbKey, filter: &str, limit: usize) -> Result<Vec<HistoryEntry>, StoreError>;
    pub fn set_history_favorite(&self, id: i64, favorite: bool) -> Result<(), StoreError>;
    pub fn delete_history(&self, id: i64) -> Result<(), StoreError>;
}

// store/favorites.rs
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TableRef { pub schema: String, pub name: String }
impl Store {
    /// Favorite tables of every database on `server_name`, by database, each list sorted.
    pub fn favorite_tables(&self, server_name: &str) -> Result<std::collections::BTreeMap<String, Vec<TableRef>>, StoreError>;
    pub fn set_favorite_table(&self, key: &DbKey, table: &TableRef, favorite: bool) -> Result<(), StoreError>;
}

// ui/grid.rs
pub fn column_widths(rs: &ResultSet, sample_rows: usize, char_width: f32, min: f32, max: f32) -> Vec<f32>;
pub fn show_grid(ui: &mut egui::Ui, rs: &ResultSet, widths: &[f32]);

// ui/editor.rs
/// The SQL to run: the selected text if the selection is non-empty, else the whole buffer.
pub fn sql_to_run(text: &str, selection: Option<std::ops::Range<usize>>) -> &str; // char indices
pub struct Editor { pub text: String, /* private: selection */ }
impl Editor {
    pub fn new() -> Self;
    pub fn set_text(&mut self, text: String);                     // replaces the buffer, clears the selection
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<String>;  // Some(sql) on Ctrl+Enter or the Run button
}

// ui/connect.rs
pub fn validate(cfg: &ConnConfig) -> Result<(), String>;

// ui/session.rs — pure UI state reducer (no egui), testable without a window
#[derive(Clone, Debug, PartialEq)]
pub enum Status { Idle, Running { rows: u64 }, Done { rows: u64, elapsed: std::time::Duration }, Failed(String) }
#[derive(Default)]
pub struct Session {
    pub server: Option<String>,   // Some(version line) while connected
    pub context: Option<DbKey>,   // the database queries run in, while connected
    pub query_id: u64,            // id of the latest query; events of older queries are ignored
    pub sets: Vec<ResultSet>,     // result sets of the latest query, by set_index
    pub status: Status,           // Default = Idle
    pub connect_error: Option<String>,
}
impl Session {
    pub fn start_query(&mut self) -> u64;   // query_id += 1, sets cleared, status Running{0}; returns the new id
    pub fn is_running(&self) -> bool;
    pub fn apply(&mut self, ev: Event);     // Explored/ExploreFailed/UseFailed: no change (the app routes them)
}

// ui/profiles.rs — the connection manager
pub enum ProfileAction { Connect(Profile), Save { profile: Profile, password: Option<String> }, Delete(i64) }
pub struct ProfileManager { /* private */ }
impl ProfileManager {
    pub fn new(profiles: Vec<Profile>) -> Self;
    pub fn set_profiles(&mut self, profiles: Vec<Profile>);
    pub fn set_error(&mut self, error: Option<String>);
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction>;
}
/// Profiles by folder (sorted), each folder's profiles by environment, then name.
pub fn grouped(profiles: &[Profile]) -> Vec<(&str, Vec<&Profile>)>;
pub fn environment_color(env: Environment) -> egui::Color32;

// ui/explorer.rs — the object tree, loaded lazily
pub enum ExplorerAction { Send(Command), InsertSql(String), ToggleFavorite { database: String, table: TableRef } }
pub struct Explorer { /* private */ }
impl Explorer {
    pub fn new() -> Self;
    pub fn reset(&mut self);                                   // forget every node (connect/disconnect)
    pub fn request(&mut self, node: Node) -> Option<Command>;  // Explore for a node neither loaded nor loading
    pub fn apply(&mut self, ev: &Event) -> bool;               // true when it was an answer this explorer awaited
    pub fn show(&mut self, ui: &mut egui::Ui, current_db: Option<&str>,
                favorites: &std::collections::BTreeMap<String, Vec<TableRef>>) -> Vec<ExplorerAction>;
}
/// `SELECT TOP (1000) * FROM [db].[schema].[table];`
pub fn select_top_sql(database: &str, table: &TableRef) -> String;

// ui/history.rs — the query log of the current database
pub enum HistoryAction { Load(String), Run(String), SetFavorite { id: i64, favorite: bool }, Delete(i64), FilterChanged }
pub struct HistoryPanel { /* private */ }
impl HistoryPanel {
    pub fn new() -> Self;
    pub fn filter(&self) -> &str;
    pub fn set_entries(&mut self, entries: Vec<HistoryEntry>);
    pub fn show(&mut self, ui: &mut egui::Ui, now_ms: i64) -> Option<HistoryAction>;
}
/// One line of at most `max_chars` characters: whitespace runs collapsed, "…" when cut.
pub fn preview(sql: &str, max_chars: usize) -> String;
/// "just now", "5 min ago", "3 h ago", "2 d ago", else "YYYY-MM-DD" (UTC).
pub fn relative_time(now_ms: i64, then_ms: i64) -> String;

// ui/app.rs
pub struct App { /* private */ }
impl App { pub fn new(cc: &eframe::CreationContext<'_>) -> Self; }
impl eframe::App for App { /* … */ }
```

## Window layout

```
┌ connection bar (environment colour) ── profile · env · READ ONLY · server ── Disconnect ┐
├ explorer (left, resizable) ┬ editor [Run] (Ctrl+Enter) ─────────────────┬ history (right)┤
│ ▸ db                       │                                           │ filter         │
│   ★ favorites              ├ Result 1 (n rows) │ Result 2 …            │ ★ SELECT …     │
│   ▸ schema                 │ grid (visible rows only)                  │   SELECT …     │
│     ▸ Tables ▸ Views …     │                                           │                │
├────────────────────────────┴───────────────────────────────────────────┴────────────────┤
│ status: n rows in 1.23 s / error in red                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────┘
 Not connected: the connection manager window (folders → profiles, edit form) instead.
```

## Performance rules

- Cell text is formatted once on the DB thread (`write_cell` into the arena). The UI never formats a cell.
- No per-cell or per-row heap allocation on the hot path (`push_cell` appends to the arena).
- Chunks: `max_rows` 2 000, `max_age` 50 ms (first rows reach the screen fast, big results stay cheap).
- The grid renders only visible rows (`TableBuilder … body(|b| b.rows(h, n, …))`); column widths are computed
  once per result set from a sample, not per frame.
- Explorer nodes load once on first expand; the tree draws from the cache. History and favorites load on
  context change or filter change, never per frame.
- Targets (M-14): ingest 1 000 000 rows × 10 columns through `Batcher` + `ResultSet::append` in < 1 s
  release; memory ≤ text bytes + 4 B/cell + 1 bit/cell.

## Deferred scope (no card touches this)

Query cancel, timeouts, Windows/Kerberos auth, syntax highlighting, autocomplete, CSV/clipboard export, cell
viewer, multiple editor tabs, confirm-before-write on prod, execution plans, quick object search, sync
between machines, multiple connections, editing data, result sorting/filtering.
