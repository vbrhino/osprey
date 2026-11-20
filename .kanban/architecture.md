# Osprey — architecture

Native SQL Server client. Performance first: stream rows, never block the UI, render only visible rows,
format every cell once. Safety first on shared servers: saved connections keep their passwords in the OS
keychain, and a read-only connection is gated by the app itself, never by the login's rights.

## Libraries (pinned in `Cargo.toml`; only dependency cards edit it)

| Need | Crate | Why |
|---|---|---|
| TDS driver | `tiberius =0.13.0` (`tds80`, `rustls`, `chrono`, `rust_decimal`, no default features), vendored in `vendor/tiberius` via `[patch.crates-io]`. Patch: `QueryItem::Info(TokenInfo)` (`PRINT`, statistics), `QueryItem::RowCount(u64)` (DONE/DONEINPROC with `DONE_COUNT`, once per statement, also inside a procedure), `QueryItem::Error(TokenError)` (every error) in stream order; the stream still ends with the first error as `Err`. `TokenInfo` has getters; `TokenInfo`/`TokenError` are exported at the crate root. `QueryStream::columns` drops messages it skips | mature (Prisma), streaming `QueryStream`, pure Rust TLS |
| async runtime | `tokio 1` (`rt`, `net`, `time`, `sync`) + `tokio-util 0.7` (`compat`) | tiberius is runtime-agnostic; `compat_write()` adapts `TcpStream` |
| stream helpers | `futures-util 0.3` | `TryStreamExt::try_next` on `QueryStream` |
| GUI | `eframe`/`egui`/`egui_extras =0.37.0` | immediate mode, `TableBuilder::body(..).rows(h, n, ..)` renders only visible rows |
| errors | `thiserror 2` | typed errors in library modules |
| secrets | `keyring =4.2.0` (default `v1`: macOS Keychain, Linux Secret Service) | OS-encrypted, unlocked by the login session; no secret in any file |
| local store | `rusqlite =0.41.1` (`bundled`) | profiles, history, favorites in one file; upserts, indexed filters |
| data dir | `directories =6.0.0` | platform data dir (`~/Library/Application Support`, `$XDG_DATA_HOME`) |
| JSON | `serde_json =1.0.154` | export as JSON, pretty JSON in the cell viewer, AI provider args |
| file dialogs | `rfd =0.18.0` | native save dialog for exports |
| XML | `roxmltree =0.21.2` | showplan XML → plan tree, pretty XML in the cell viewer |
| Redis | `redis =1.8.1` (`tls-rustls`, `tls-rustls-insecure`, `tls-rustls-webpki-roots`, no default features) | sync client on the connection's thread, `rediss://` |
| SQL Server driver patch | `vendor/tiberius` = tiberius 0.13.0 + a small patch (info messages, done counts, every error) via `[patch.crates-io]` | upstream drops these tokens; `scripts/tiberius-patch.sh` shows and re-applies the diff on a newer release; back to the registry crate once upstream exposes them |
| HTTP (Elasticsearch) | `ureq =3.4.3` (`rustls`, no default features) | sync client on the connection's thread; same rustls 0.23 as redis/tiberius |
| UI tests (dev) | `egui_kittest =0.37.0` (`eframe`, `snapshot`, `wgpu`) | drives the real `App` headless through AccessKit; renders screenshots |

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

- Channels: `std::sync::mpsc`. No `Arc<Mutex<..>>` shared state between threads. One exception, a flag:
  `WorkerHandle::cancel: Arc<AtomicBool>` (the DB thread is inside a query and reads no commands then).
- Cancel: the UI sets the flag; the worker polls it while it awaits the next stream item (50 ms
  `tokio::time::timeout` around `try_next`), then drops the stream and the client (closing the socket
  aborts the server query), reconnects with the kept config, re-runs `USE` of the database it was in, and
  reports `QueryFailed { "cancelled" }` (then `ContextChanged` if the key differs).
  The flag is cleared at the start of every `Execute` and `Explain`.
- AI thread: `ai::runner` spawns the configured command per request, writes the prompt to its stdin and
  streams stdout back as `AiEvent::Chunk`; cancel kills the process.
- Exports run on a short-lived thread with a clone of the result set; the UI shows "exporting…".
- The UI never awaits a server; it drains `try_recv()` each frame.
- One client, one command at a time: an `Explore` sent during a long query waits in the channel behind it.
- A second (reading) connection serves explorer, definition, catalog and health reads, so session options (`ROWCOUNT`, `SHOWPLAN_*`, `TEXTSIZE`) of the main connection cannot bend them; it follows the main connection's database with `USE`.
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

**Single-use override.** On a read-only connection the editor bar shows `Allow writes for next run`. Running
with it on opens a dialog naming the database and the gate's reason; Confirm sends
`Execute { allow_write: true }`, which skips gate and backstop for that one command. The toggle resets after
that run, whatever its outcome. `allow_write` on a connection that is not read-only changes nothing.

**Confirm before write** is a setting per database (`DbKey`), stored in `db_settings`; unset means off. On a
`ContextChanged` to a database without a setting, reached through an `Acceptance` or `Production` profile,
the app stores `on`. The explorer's database menu and the connection bar toggle it. When on, a script that `check_read_only` refuses opens a confirm
dialog (database, reason, first lines of the script) before it is sent. The classifier is the gate itself.

`ui::run_gate::decide` is the one pure function behind both dialogs.

**Execution plans.** Estimated (`Explain { actual: false }`): `SET SHOWPLAN_XML ON` alone, the batches, then
`SET SHOWPLAN_XML OFF` on every path; if `ON` fails nothing else is sent. Nothing executes, so it passes no
gate, but on a read-only connection it still runs inside the backstop transaction. Actual plans execute:
gate, backstop and confirm dialogs apply as for a run.

## AI

Enabler first: the app turns its own state into context, the user's provider turns context into text, the
app turns text back into editor actions. No provider is built in; every user configures their own.

```
 app state ──ai::context::build──▶ AiContext ──render()──▶ prompt text ──ai::tasks::prompt(task)──▶
 ai::runner (configured command, stdin → stdout, streamed) ──▶ answer text ──ai::tasks::sql_blocks──▶
 [Insert] [Replace] [Run] (Run goes through the normal run gate and confirm)
```

- Provider kind (this round): **external command** — program + args (`claude -p`, `qwen`, a script).
  Settings: `ai_providers` table (name, program, args as a JSON array, `local` flag, default).
- Data boundary: the context always holds the database key and environment, the editor SQL and selection,
  the last error, and table/column names and types of the objects the SQL names (from the completion
  catalog). Result rows only when the user ticks `include results` for that request (max 50 rows, cells cut
  at 200 chars). A profile with `ai_local_only` can only use providers flagged `local`.
- Tasks: Ask (free text → SQL), Explain, Optimize, Format/clean up, Fix error. Every task asks for SQL in
  ```` ```sql ```` fenced blocks; the panel offers Insert/Replace/Run per block.
- Later rounds (not now): HTTP providers, the AI running read-only queries itself (tool loop), multi-turn.

## Identity of a database

History and favorite tables belong to a database, not to a profile: `DbKey { server_name, database }` as
the server reports them (`SERVERPROPERTY('ServerName')`, `DB_NAME()`), read after connect and after every
command that can change the database. Two profiles (or a tunnel alias) to the same server share history.

## Local store

One SQLite file `<data dir>/osprey/store.sqlite3`, WAL, `PRAGMA user_version` migrations.

| Table | Columns | Key |
|---|---|---|
| `profiles` | `id`, `folder`, `name`, `environment`, `host`, `port`, `database`, `user`, `trust_cert`, `encrypt`, `read_only` | `id` (no password column) |
| `history` | `id`, `server_name`, `database`, `sql`, `first_run`, `last_run` (unix ms), `run_count`, `favorite` | unique `(server_name, database, sql)` |
| `favorite_tables` | `server_name`, `database`, `schema`, `name` | all four |
| `db_settings` (v2) | `server_name`, `database`, `confirm_writes` | `(server_name, database)` |
| `ai_providers` (v2) | `id`, `name`, `program`, `args` (JSON array), `local`, `is_default` | `id` |
| `tabs` (v2) | `position`, `title`, `sql` | `position` |
| `profiles.ai_local_only` (v2) | `INTEGER NOT NULL DEFAULT 0` | — |
| `profiles.kind` (v3) | `TEXT NOT NULL DEFAULT 'mssql'` | — |
| `profiles.color` (v3) | `TEXT` (`#rrggbb`, NULL = environment default) | — |
| `tabs.profile_id` (v3) | `INTEGER` (NULL = no connection) | — |
| `recent_objects` (v9) | `server_name`, `database`, `schema`, `name`, `last_used` (unix ms), `uses` | `(server_name, database, schema, name)` |
| `schema_marks` (v8) | `server_name`, `database`, `schema`, `mark` (`favorite` \| `hidden`) | `(server_name, database, schema)` |
| `profiles.tenant`, `profiles.namespace`, `profiles.issuer_url`, `profiles.audience` (v10) | `TEXT` (NULL = the engine does not use it, or its default) | — |

Passwords: keychain service `osprey`, account `profile-<id>`. `ConnConfig`'s `Debug` prints `***` for a
password, so no panic, log or `{:?}` leaks one.

## Module tree (each card fills exactly one file unless it says otherwise)

```
src/
  lib.rs            pub mod sql; pub mod model; pub mod conn; pub mod db; pub mod kv; pub mod es; pub mod engine; pub mod store; pub mod ai; pub mod ui;
  main.rs           eframe::run_native → ui::app::App
  sql/mod.rs        pub mod batch; pub mod lex; pub mod readonly;
  sql/batch.rs      M-02
  sql/lex.rs        N-04
  sql/readonly.rs   N-05
  model/mod.rs      pub mod result; pub mod cell; pub mod export; pub mod plan;
  model/result.rs   M-03
  model/cell.rs     M-04
  conn/mod.rs       pub mod config;
  conn/config.rs    M-05, N-03 (read_only, DbKey, redacted Debug)
  db/mod.rs         pub mod catalog; pub mod protocol; pub mod worker;
  db/catalog.rs     N-06, P-07 (definition, completion catalog)
  db/protocol.rs    M-06, N-07, P-04
  db/worker.rs      M-07, M-08, N-08 (gate, context, USE), N-09 (explore), P-05 (allow_write, cancel),
                    P-06 (explain), P-08 (definition, catalog)
  store/mod.rs      pub mod db; pub mod profiles; pub mod secrets; pub mod history; pub mod favorites;
                    pub mod settings; pub mod tabs; pub mod ai;
  store/db.rs       N-10
  store/profiles.rs N-11, P-03 (ai_local_only)
  store/secrets.rs  N-12
  store/history.rs  N-13
  store/favorites.rs N-14
  store/settings.rs P-02 (db_settings; migration 2 in store/db.rs)
  store/tabs.rs     P-22
  store/ai.rs       P-28
  model/export.rs   P-11
  model/plan.rs     P-19
  ai/mod.rs         pub mod context; pub mod tasks; pub mod runner;
  ai/context.rs     P-25
  ai/tasks.rs       P-26
  ai/runner.rs      P-27
  ui/mod.rs         pub mod grid; pub mod editor; pub mod connect; pub mod session; pub mod profiles;
                    pub mod explorer; pub mod history; pub mod run_gate; pub mod cell_view; pub mod complete;
                    pub mod palette; pub mod plan_view; pub mod tabs; pub mod ai_panel; pub mod settings;
                    pub mod app;
  ui/grid.rs        M-09, P-12 (selection, copy)
  ui/editor.rs      M-10, N-02 (Ctrl+Enter, Run button, set_text), P-16 (completion popup, F12)
  ui/connect.rs     M-11 (`validate`)
  ui/session.rs     M-12, N-15 (context)
  ui/profiles.rs    N-17, P-03 (ai_local_only)
  ui/explorer.rs    N-16, P-18 (Script definition, confirm-writes toggle)
  ui/history.rs     N-18
  ui/run_gate.rs    P-09
  ui/cell_view.rs   P-13
  ui/complete.rs    P-15
  ui/palette.rs     P-17
  ui/plan_view.rs   P-20
  ui/tabs.rs        P-23
  ui/ai_panel.rs    P-30
  ui/settings.rs    P-29
  ui/app.rs         M-13, N-19, N-20, P-10, P-14, P-18, P-21, P-24, P-31
  ui/app/*.rs       P-35 split; Q-06, Q-24, Q-25, Q-13, Q-15, Q-17, Q-23 (in that order)
  ui/explorer.rs    Q-12 (OpenTable)  ui/grid.rs Q-09  ui/tabs.rs Q-10, Q-14  ui/profiles.rs Q-05
  ui/icons.rs       Q-02          ui/theme.rs        Q-02
  ui/filter_bar.rs  Q-11          ui/link.rs         Q-13
  ui/conn_tree.rs   Q-16          ui/key_tree.rs     Q-22
  model/sort.rs     Q-07          sql/table_query.rs Q-08
  kv/mod.rs         pub mod command; pub mod readonly; pub mod reply; pub mod protocol; pub mod worker;
  kv/command.rs     Q-18          kv/readonly.rs     Q-19
  kv/reply.rs       Q-20          kv/protocol.rs, kv/worker.rs Q-21
  assets/fonts/     Inter, JetBrains Mono, Phosphor + licences (overseer)
  engine/mod.rs     R-10, R-18 (Kind, Caps, check_read_only)
  engine/event.rs   T-06 (Event, Item, Refused; db::protocol, db::catalog and sql::readonly re-export them)
  model/filter.rs   T-06 (Filter, FilterOp; sql::table_query re-exports them)
  es/mod.rs         pub mod console; pub mod readonly; pub mod reply; pub mod protocol; pub mod worker;
  es/console.rs     R-13          es/readonly.rs     R-14
  es/reply.rs       R-15          es/protocol.rs, es/worker.rs R-16
  ui/index_tree.rs  R-17          ui/link.rs Backend verbs R-12, Es R-18, indices R-19
  pulsar/mod.rs     pub mod console; pub mod protocol; pub mod readonly; pub mod reply; pub mod token; pub mod worker;
  pulsar/{console,readonly,reply,protocol,token,worker}.rs   Y-33
  engine/http.rs    Y-33 (base64, percent_decode, encode_non_ascii, excerpt — the HTTP text bits es and pulsar share)
  model/json.rs     Y-33 (flatten, JsonKind, meta, push_cell — a server's JSON as the grid reads it)
  tests/live_pulsar.rs  Y-33 (ignored; PULSAR_TEST_URL, loopback only)
examples/bench_ingest.rs   M-14
tests/live.rs              M-08, M-15, N-08, N-09 (ignored; MSSQL_TEST_HOST/PORT/PASSWORD, user sa)
tests/live_redis.rs        Q-21 (ignored; REDIS_TEST_*)
tests/live_es.rs           R-16 (ignored; ES_TEST_*, user elastic)
tests/fixtures/demo_shop.sql, examples/seed_fixtures.rs   R-05
tests/uat/                 R-08, R-09 (ignored; all test env vars; screenshots in target/uat/)
examples/perf_core.rs      R-04          examples/perf_frames.rs   R-07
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
    // Pulsar only (v10); NULL in the row for every other engine. `user`/`password` are its OAuth2
    // client id and secret, the secret living in the credential store as for every other engine.
    pub tenant: Option<String>, pub namespace: Option<String>,
    pub issuer_url: Option<String>, pub audience: Option<String>,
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
/// Every table, view, procedure and function of a database, with the columns of tables and views.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogObject { pub schema: String, pub name: String, pub kind: ObjectKind, pub columns: Vec<Item> }
/// The source of a view, procedure or function (`OBJECT_DEFINITION`), or a `CREATE TABLE` built from the
/// columns and primary key of a table; one row, one column.
pub fn definition_query(database: &str, schema: &str, object: &str) -> (String, Vec<String>);
/// One row per (object, column) of `database`; objects without columns (procedures) have one row with NULL column.
pub fn catalog_query(database: &str) -> String;
pub async fn definition(client: &mut Client<Compat<TcpStream>>, database: &str, schema: &str, object: &str) -> Result<String, String>;
pub async fn catalog(client: &mut Client<Compat<TcpStream>>, database: &str) -> Result<Vec<CatalogObject>, String>;
/// Runs `children_query(node)` on `client` and collects one `Item` per row (columns: name, detail).
pub async fn children(client: &mut tiberius::Client<tokio_util::compat::Compat<tokio::net::TcpStream>>, node: &Node)
    -> Result<Vec<Item>, String>;

// db/protocol.rs
pub enum Command {
    Connect(ConnConfig),
    Execute { query_id: u64, sql: String, allow_write: bool },   // allow_write: single-use read-only override
    Explain { query_id: u64, sql: String, actual: bool },        // estimated: SHOWPLAN_XML; actual: STATISTICS XML
    Explore { request_id: u64, node: Node }, UseDatabase(String),
    Definition { request_id: u64, database: String, schema: String, object: String },
    LoadCatalog { database: String },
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
    Plan { query_id: u64, xml: Vec<String> },                     // one showplan per statement
    Definition { request_id: u64, text: String },
    DefinitionFailed { request_id: u64, message: String },
    Catalog { database: String, objects: Vec<CatalogObject> },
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
pub struct WorkerHandle {
    pub commands: std::sync::mpsc::Sender<Command>, pub events: std::sync::mpsc::Receiver<Event>,
    pub cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,   // set by the UI; cancels the running query
}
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
    pub fn open_default() -> Result<Self, StoreError>;          // <data dir>/osprey/store.sqlite3, dirs created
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

// store/secrets.rs — OS keychain, service "osprey", account "profile-<id>"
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
pub fn column_widths(rs: &ResultSet, sample_rows: usize, char_width: f32, min: f32, max: f32,
                     formats: CellFormat, documents: bool) -> Vec<f32>;

// ui/editor.rs
/// The SQL to run: the selected text if the selection is non-empty, else the whole buffer.
pub fn sql_to_run(text: &str, selection: Option<std::ops::Range<usize>>) -> &str; // char indices
pub struct Editor { pub text: String, /* private: selection */ }
impl Editor {
    pub fn new() -> Self;
    pub fn set_text(&mut self, text: String);                     // replaces the buffer, clears the selection
    // show(ui, catalog) -> Option<EditorAction>: see the editor additions below
}

// ui/connect.rs
pub fn validate(cfg: &ConnConfig) -> Result<(), String>;

// ui/session.rs — pure UI state reducer (no egui), testable without a window
#[derive(Clone, Debug, PartialEq)]
pub enum Status { Idle, Running { rows: u64 }, Done { rows: u64, elapsed: std::time::Duration }, Failed(String) }
#[derive(Default)]
pub struct Session {               // holds no rows: result rows live only in the tab that ran the query
    pub server: Option<String>,   // Some(version line) while connected
    pub context: Option<DbKey>,   // the database queries run in, while connected
    pub query_id: u64,            // id of the latest query; events of older queries are ignored
    pub status: Status,           // Default = Idle; Running counts rows of `Rows` events
    pub connect_error: Option<String>,
}
impl Session {
    pub fn start_query(&mut self) -> u64;   // query_id += 1, status Running{0}; returns the new id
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
pub enum ExplorerAction { Send(Command), InsertSql(String), ToggleFavorite { database: String, table: TableRef },
                          ScriptDefinition { database: String, schema: String, name: String },
                          SetConfirmWrites { database: String, on: bool } }
pub struct Explorer { /* private */ }
impl Explorer {
    pub fn new() -> Self;
    pub fn reset(&mut self);                                   // forget every node (connect/disconnect)
    pub fn request(&mut self, node: Node) -> Option<Command>;  // Explore for a node neither loaded nor loading
    pub fn apply(&mut self, ev: &Event) -> bool;               // true when it was an answer this explorer awaited
    pub fn show(&mut self, ui: &mut egui::Ui, current_db: Option<&str>,
                favorites: &std::collections::BTreeMap<String, Vec<TableRef>>,
                confirm_writes: &std::collections::BTreeMap<String, bool>) -> Vec<ExplorerAction>;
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

### Interfaces: settings, tabs, AI, export, plans, editor tools (fixed)

```rust
// store/settings.rs (schema v2 in store/db.rs: db_settings, ai_providers, tabs, profiles.ai_local_only)
impl Store {
    /// The stored confirm-before-write setting of a database; None = never set.
    pub fn confirm_writes(&self, key: &DbKey) -> Result<Option<bool>, StoreError>;
    pub fn set_confirm_writes(&self, key: &DbKey, on: bool) -> Result<(), StoreError>;
}
// store/profiles.rs: Profile gains `pub ai_local_only: bool` (stored, default false)

// store/tabs.rs
#[derive(Clone, Debug, PartialEq)]
pub struct SavedTab { pub title: String, pub sql: String }
impl Store {
    pub fn tabs(&self) -> Result<Vec<SavedTab>, StoreError>;               // by position
    pub fn save_tabs(&self, tabs: &[SavedTab]) -> Result<(), StoreError>;  // replaces all, one transaction
}

// store/ai.rs
#[derive(Clone, Debug, PartialEq)]
pub struct AiProvider { pub id: Option<i64>, pub name: String, pub program: String, pub args: Vec<String>,
                        pub local: bool, pub is_default: bool }
impl Store {
    pub fn ai_providers(&self) -> Result<Vec<AiProvider>, StoreError>;           // by name
    pub fn save_ai_provider(&self, p: &AiProvider) -> Result<i64, StoreError>;   // is_default true clears it on the others
    pub fn delete_ai_provider(&self, id: i64) -> Result<(), StoreError>;
}

// model/export.rs — streaming writers, no whole-file String
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format { Csv, Tsv, Json, Markdown, Insert }
impl Format { pub const ALL: [Format; 5]; pub fn extension(self) -> &'static str; pub fn label(self) -> &'static str; }
/// Writes `rows` (all when None) of `rs` in `format`; `table` names the target of Insert ("[dbo].[t]").
pub fn export(rs: &ResultSet, rows: Option<std::ops::Range<usize>>, format: Format, table: &str,
              out: &mut dyn std::io::Write) -> std::io::Result<()>;
/// TSV of `rows` with every cell in its display form — the plain copy, and the only copy path that
/// formats; `export` and every other format keep the canonical text.
pub fn copy_tsv(rs: &ResultSet, rows: Option<std::ops::Range<usize>>, order: Option<&[u32]>,
                formats: CellFormat, out: &mut dyn std::io::Write) -> std::io::Result<()>;

// model/format.rs — how the grid and the plain copy show a cell; the arena keeps the canonical text
pub enum NumberFormat { Plain, Comma, Dot }        // 1234.56 / 1,234.56 / 1.234,56
pub enum DateFormat { Iso, DayMonthYear }          // 2026-11-16 / 16/11/2026
pub enum NullDisplay { Null, Symbol, Empty }       // NULL / ∅ / nothing
/// How far a column's server type matters for its display form.
pub enum ColumnType { Integer, Decimal, Float, Date, DateTime, DateTimeOffset, Time, Other }
impl ColumnType { pub fn parse(type_name: &str) -> Self; }
pub struct CellFormat { pub numbers: NumberFormat, pub dates: DateFormat, pub null: NullDisplay }
impl CellFormat {
    /// Whether every cell is drawn as the server sent it.
    pub fn is_canonical(&self) -> bool;
    /// `text` of a column of `ty` in this form; the text itself when nothing was chosen.
    pub fn display<'a>(&self, text: &'a str, ty: ColumnType) -> std::borrow::Cow<'a, str>;
}

// model/plan.rs — one showplan XML as a tree
#[derive(Clone, Debug, PartialEq)]
pub struct PlanNode {
    pub physical_op: String, pub logical_op: String, pub object: Option<String>,   // "[db].[s].[t].[ix]"
    pub estimated_rows: f64, pub actual_rows: Option<u64>, pub subtree_cost: f64, pub own_cost: f64,
    pub warnings: Vec<String>, pub children: Vec<PlanNode>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Plan { pub statement: String, pub total_cost: f64, pub roots: Vec<PlanNode> }
pub fn parse_showplan(xml: &str) -> Result<Vec<Plan>, String>;   // one Plan per StmtSimple

// ui/run_gate.rs
#[derive(Clone, Debug, PartialEq)]
pub enum Gate { Run { allow_write: bool }, Confirm { kind: ConfirmKind, reason: String } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmKind { Override, Write }
/// What a run request does: `read_only` and `override_on` of the connection, `confirm_writes` of the database.
pub fn decide(sql: &str, read_only: bool, override_on: bool, confirm_writes: bool) -> Gate;
pub struct ConfirmDialog { /* private: sql, database, kind, reason */ }
impl ConfirmDialog {
    pub fn new(sql: String, database: String, kind: ConfirmKind, reason: String) -> Self;
    pub fn show(&mut self, ctx: &egui::Context) -> Option<bool>;   // Some(true) confirm, Some(false) cancel
    pub fn sql(&self) -> &str;
    pub fn kind(&self) -> ConfirmKind;
}

// ui/grid.rs additions
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection { pub row: usize, pub col: usize }
/// Draws the grid; clicking a cell selects it. Returns the selection after this frame.
pub fn show_grid(ui: &mut egui::Ui, rs: &ResultSet, widths: &[f32], selected: Option<Selection>) -> Option<Selection>;
/// TSV of one row (no header) in `formats`, for Ctrl+C on a row.
pub fn row_tsv(rs: &ResultSet, row: usize, formats: CellFormat) -> String;

// ui/cell_view.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pretty { Json, Xml, Text }
/// Detects JSON (object/array) or XML (starts with '<'), returns the pretty text; Text when neither parses.
pub fn prettify(text: &str) -> (Pretty, String);
pub fn show_cell(ui: &mut egui::Ui, column: &str, value: Option<&str>);   // NULL shown as "NULL"

// ui/complete.rs — completion engine (pure)
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate { pub label: String, pub insert: String, pub detail: String }
/// Candidates at `cursor` (char index) of `text`: after FROM/JOIN/UPDATE/INTO tables and views; after `x.`
/// the columns of the table aliased or named `x`; else keywords, tables, and columns of the tables in FROM.
/// The word before the cursor filters (case-insensitive prefix, then substring). At most `limit`.
pub fn complete(text: &str, cursor: usize, catalog: &[CatalogObject], limit: usize) -> (std::ops::Range<usize>, Vec<Candidate>);
/// The identifier (`[s].[t]`, `s.t`, `t`) under `cursor`, for go-to-definition.
pub fn identifier_at(text: &str, cursor: usize) -> Option<(Option<String>, String)>;

// ui/editor.rs additions
pub enum EditorAction { Run(String), Explain { sql: String, actual: bool }, GoToDefinition { schema: Option<String>, name: String } }
impl Editor {
    /// Ctrl+Enter / Run → Run; Ctrl+L → Explain{actual:false}; Ctrl+Shift+L → Explain{actual:true};
    /// F12 → GoToDefinition; Ctrl+Space or typing a word char opens the completion popup over `catalog`.
    pub fn show(&mut self, ui: &mut egui::Ui, catalog: &[CatalogObject]) -> Option<EditorAction>;
}

// ui/palette.rs — Ctrl+P quick object search
pub struct Palette { /* private: open, query, selected */ }
pub enum PaletteAction { SelectTop { schema: String, name: String }, Definition { schema: String, name: String }, InsertName(String) }
impl Palette { pub fn new() -> Self; pub fn open(&mut self); pub fn show(&mut self, ctx: &egui::Context, catalog: &[CatalogObject]) -> Option<PaletteAction>; }
/// Objects matching `query` best first: exact name, prefix, word-start ("ord li" → order_lines), substring.
pub fn rank<'a>(query: &str, catalog: &'a [CatalogObject], limit: usize) -> Vec<&'a CatalogObject>;

// ui/plan_view.rs
pub fn show_plan(ui: &mut egui::Ui, plan: &Plan);   // tree; per node op, object, rows (est/actual), cost % bar, warnings
/// Share of the plan's total cost spent in this node itself, 0..=1.
pub fn cost_share(node: &PlanNode, total: f64) -> f32;

// ui/tabs.rs — editor tabs; results stay with the tab that ran them
pub struct Tab { pub title: String, pub editor: Editor, pub sets: Vec<ResultSet>, pub status: Status,
                 pub plans: Vec<Plan>, pub pinned: Vec<(String, ResultSet)> }
pub struct Tabs { /* private: tabs, active, running: Option<(usize, u64)> */ }
impl Tabs {
    pub fn new(saved: Vec<SavedTab>) -> Self;                 // at least one tab
    pub fn active(&mut self) -> &mut Tab;
    pub fn add(&mut self) -> usize; pub fn close(&mut self, index: usize); pub fn select(&mut self, index: usize);
    /// Marks the active tab as running `query_id`; its sets and plans are cleared.
    pub fn start(&mut self, query_id: u64);
    /// The tab running `query_id`, if any (results of a query go there, whichever tab is active).
    pub fn running(&mut self, query_id: u64) -> Option<&mut Tab>;
    pub fn finish(&mut self);
    pub fn pin(&mut self, set_index: usize);                 // copies a set of the active tab into its pinned list
    pub fn saved(&self) -> Vec<SavedTab>;
    pub fn show_bar(&mut self, ui: &mut egui::Ui);           // tab strip: select, close (×), add (+), rename (double-click)
}

// ai/context.rs
#[derive(Clone, Debug, PartialEq)]
pub struct AiContext {
    pub database: Option<DbKey>, pub environment: Option<Environment>, pub read_only: bool,
    pub sql: String, pub selection: Option<String>, pub last_error: Option<String>,
    pub tables: Vec<CatalogObject>,                          // the objects the SQL names, with columns
    pub result: Option<ResultSummary>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ResultSummary { pub columns: Vec<ColumnMeta>, pub row_count: usize, pub rows: Vec<Vec<Option<String>>> }
pub struct ContextInput<'a> {
    pub database: Option<&'a DbKey>, pub environment: Option<Environment>, pub read_only: bool,
    pub sql: &'a str, pub selection: Option<&'a str>, pub last_error: Option<&'a str>,
    pub catalog: &'a [CatalogObject], pub result: Option<&'a ResultSet>, pub include_rows: bool,
}
/// Rows only when include_rows (max 50 rows, cells cut at 200 chars); tables = catalog objects the SQL names.
pub fn build(input: &ContextInput<'_>) -> AiContext;
impl AiContext { pub fn render(&self) -> String; }        // stable Markdown sections, schema before volatile parts

// ai/tasks.rs
#[derive(Clone, Debug, PartialEq)]
pub enum Task { Ask(String), Explain, Optimize, Format, FixError }
/// The full prompt: role + rules (T-SQL for SQL Server, answer SQL in ```sql blocks, never invent tables)
/// + rendered context + the task.
pub fn prompt(task: &Task, context: &AiContext) -> String;
/// Every ```sql (or untagged ```) fenced block of `answer`, trimmed, in order.
pub fn sql_blocks(answer: &str) -> Vec<String>;

// ai/runner.rs — one AI thread, one request at a time
pub enum AiCommand { Run { request_id: u64, provider: AiProvider, prompt: String }, Cancel, Shutdown }
#[derive(Debug)]
pub enum AiEvent { Chunk { request_id: u64, text: String }, Done { request_id: u64 },
                   Failed { request_id: u64, message: String } }
pub struct AiHandle { pub commands: std::sync::mpsc::Sender<AiCommand>, pub events: std::sync::mpsc::Receiver<AiEvent> }
/// Starts the AI thread; `notify` after every event. A request runs `provider.program` with `provider.args`,
/// the prompt on stdin, stdout streamed in chunks; non-zero exit → Failed with the last stderr lines;
/// 300 s without output → Failed("timeout"); Cancel kills the process.
pub fn spawn(notify: impl Fn() + Send + 'static) -> AiHandle;

// ui/settings.rs — AI provider settings window
pub enum SettingsAction { Save(AiProvider), Delete(i64) }
pub struct Settings { /* private */ }
impl Settings { pub fn new(providers: Vec<AiProvider>) -> Self; pub fn set_providers(&mut self, p: Vec<AiProvider>);
                pub fn show(&mut self, ctx: &egui::Context, open: &mut bool) -> Option<SettingsAction>; }
/// `program` + args split shell-like (quotes respected), for the single "command" text field.
pub fn split_command(line: &str) -> Result<(String, Vec<String>), String>;

// ui/ai_panel.rs
pub enum AiAction { Request { task: Task, include_rows: bool, provider_id: i64 }, Cancel,
                    Insert(String), Replace(String), Run(String) }
pub struct AiPanel { /* private: input, answer, request_id, running, include_rows, provider */ }
impl AiPanel {
    pub fn new() -> Self;
    pub fn apply(&mut self, ev: &AiEvent);                 // chunks of the current request append; others ignored
    pub fn started(&mut self, request_id: u64);
    pub fn show(&mut self, ui: &mut egui::Ui, providers: &[&AiProvider], has_error: bool) -> Option<AiAction>;
}
```

## Window layout

```
┌ connection bar: (tst) profile · db ▾ · READ ONLY · confirm writes · server (weak) ── Disconnect ⚙ ┐
├ connections tree (left) ┬ tabs: ● Query 1 │ ● sales.orders × │ +                 ┬ History │ AI ┤
│ ▾ Acerta                │ editor  [Run] [Explain]                                │ filter        │
│   ▸ ● CE (tst)          ├ filter bar (table tabs): [name LIKE %ab%] × … Apply    │ ★ SELECT …    │
│   ▾ ● DICCO (prod) RO   ├ Result 1 (n rows) │ Plan │ …        Export  Copy       │   SELECT …    │
│     ▸ db ▸ schema …     │ grid ▲▼ headers (visible rows only)                    │               │
│ ▸ ● cache (redis)       │                                                        │               │
├─────────────────────────┴────────────────────────────────────────────────────────┴───────────────┤
│ status: n rows in 1.23 s / error in red                                                          │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
 ● = the profile's pill colour. No connection open: the tree alone, with New connection.
```

## Connections, table tabs, look, Redis

### Libraries and assets

`redis =1.8.1` (`default-features = false`, features `tls-rustls`, `tls-rustls-insecure`,
`tls-rustls-webpki-roots`): sync client, fits the one-thread-per-connection model; `rediss://` for hosted
Redis. Fonts are files, not crates: `assets/fonts/` holds Inter (body), JetBrains Mono (editor, grid) and
Phosphor (icons), each with its licence, loaded with `include_bytes!`. Rejected: `egui-phosphor` (0.14 is
for egui 0.36) and its one-person fork for 0.37; a generic datasource trait (an enum does it).

### Connections tree (several connections at once)

The left panel is the connections tree, IntelliJ style. Roots are profile folders, then profiles (pill dot in
the profile colour, name, `RO` lock when read-only). Expanding a profile opens its connection; it stays open
until Disconnect, so several are open at once. Under an open SQL Server profile hangs its object tree
(`Explorer`), under an open Redis profile its key tree. The connection manager window is gone: New, Edit,
Duplicate, Delete, Connect, Disconnect and New query live in the tree's context menus; the profile form opens
as a modal window.

```
 App
  ├ links: Vec<Link>            one per open profile, keyed by profile id
  │   Link { profile, backend: Backend::Sql(WorkerHandle) | Backend::Kv(KvHandle), session, explorer | keys,
  │          favorites, confirm_writes, catalog, catalog_pending, override_on, cancelling }
  ├ tabs: Tabs                  every tab is bound to one profile id (or none: "no connection")
  └ the active link = the link of the active tab; history, AI, palette and the connection bar follow it
```

- Every link drains its own event channel each frame; an event is routed to the tab running
  `(profile_id, query_id)`. Each link runs one command at a time; two links run in parallel.
- Confirm and override dialogs carry the profile id they were asked for and send to that link only.
- New query on a profile (or Ctrl+T with a profile selected) opens a tab bound to it. Saved tabs keep their
  `profile_id`; a restored tab whose profile is not open shows "not connected" and connects on Run.
- Closing a connection keeps its tabs (results stay), marks them not connected.

### Look

`ui::theme::install` sets fonts and style once in `App::new`: soft dark surfaces (not black), 6 px rounding,
roomier spacing, accent blue for selection, weak text for metadata. Icons come only from `ui::icons`
(Phosphor codepoints); no other symbol glyph appears in UI strings, because the fonts lack them (□ boxes).
The environment shows as a **pill** (rounded, tinted fill, label `tst`/`prod`/…) in the profile colour: tree
rows, the connection bar and tab titles. The connection bar is a normal bar, not a coloured one: pill, profile
name, database selector, `READ ONLY` chip, confirm-writes toggle, server version (weak), Disconnect. A
production profile adds a 2 px line in its colour under the bar.
Profile colour: `profiles.color` (`#rrggbb`, NULL = the environment default: local grey, dev green, tst amber,
acc orange, prod red).

### Table tabs, sorting and filtering

Clicking a table or view name in the tree opens a **table tab** (the arrow expands the columns): the tab's
`TableQuery` generates the SQL, the editor shows it, the tab runs it. One table tab per table: clicking it
again focuses it. Editing the SQL by hand turns the tab into a free query tab (its `TableQuery` is dropped).

- **Filter bar** above the grid of a table tab: one chip per filter (column, operator, value box, ×), Apply
  (Enter), Clear. Column header menu → "Filter on column" adds a chip with the type's default operator and
  puts the cursor in its value box. Cell menu → "Filter on this value" / "Exclude this value" adds the chip
  and runs at once (NULL → `IS NULL` / `IS NOT NULL`).
- Defaults by `ColumnMeta.type_name`: text (`char`, `varchar`, `nchar`, `nvarchar`, `text`, `ntext`, `xml`,
  `sysname`) → `LIKE N'%v%'`; numbers (`int` family, `decimal`, `numeric`, `float`, `real`, `money`) → `= v`;
  dates (`date`, `datetime*`, `time`, `datetimeoffset`) → `>= 'v'`; `bit` → `= 1`; anything else → `= N'v'`.
- Values become literals, never raw SQL: text and other values quoted with `'` doubled; a number must
  parse as a number, a bit must be 0 or 1, or the filter is refused with a message. Generated SQL passes the
  same gate as typed SQL (it is a SELECT, so it runs on read-only connections).
- **Sorting.** Clicking a header cycles ascending → descending → off (▲/▼ icon in the header). Table tab:
  the order becomes `ORDER BY` and the tab re-runs (sorting a TOP 1000 locally would lie). Free query tab:
  the loaded rows are sorted locally into a permutation `Vec<u32>` (the arena is never reordered), computed
  on a short-lived thread like an export; NULL sorts first ascending, numbers numerically, text ignoring
  case. No sorting while the query still streams.
- Display order is what the user sees and gets: selection, cell viewer, row copy and export follow the
  permutation.

### Redis (`src/kv/`, a key-value datasource)

A profile has a `kind`: `mssql` (default) or `redis`. A Redis profile uses host, port, user (ACL user,
empty = default), password (keychain), database (index, empty = 0), `encrypt` (→ `rediss://`), `trust_cert`
(→ insecure TLS), `read_only`. AI, Explain, completion and the palette are off for Redis tabs in this round.

- `kv::worker` is the Redis twin of `db::worker`: its own thread, `KvCommand` in, the shared `db::protocol::
  Event` out (`Connected`, `ConnectFailed`, `Disconnected`, `ContextChanged`, `ResultStarted`, `Rows`,
  `QueryDone`, `QueryFailed`, and `KeysScanned` for the tree), so tabs, grid, history and export work
  unchanged. `DbKey` of Redis: `server_name` = `redis://host:port`, `database` = the index as text.
- A tab's script runs one command per non-empty line (`kv::command::parse_line`: redis-cli quoting); each
  reply becomes a result set through `kv::reply::shape`.
- **Read-only** is enforced on the worker, per command, before it is sent: `kv::readonly::check_read_only`
  allows a fixed list of read commands and refuses everything else. There is no backstop (Redis has no
  rollback), so the list is the only line and fails closed. Refused even though they look like reads:
  `GETDEL`, `GETEX`, `SORT` (allowed: `SORT_RO`), `XREADGROUP`, blocking `B*` commands, `EVAL*`, `FCALL*`,
  `PUBLISH`, `PFCOUNT` (may write), `CLIENT` other than `INFO`/`LIST`/`GETNAME`/`ID`, `CONFIG` other than
  `GET`, `KEYS` (blocks a shared server; the tree uses `SCAN`), `MULTI`/`EXEC`/`WATCH`, `MONITOR`,
  `SUBSCRIBE`. The single-use override and confirm-before-write work as for SQL (the classifier is this
  function).
- Key tree: `SCAN cursor MATCH <prefix>* COUNT 1000` until 10 000 keys or the cursor ends, with `TYPE` of each
  key pipelined; keys are grouped into folders on `:`. Clicking a key opens a key tab reading one page of
  it, `kv::reply::view_command(key, kind, from)`: string `STRLEN` then `GET` ≤ 1 MiB else `GETRANGE k 0
  1048575`; hash `HSCAN k 0 COUNT 1000`; set `SSCAN k 0 COUNT 1000`; list `LRANGE k 0 999`; zset `ZRANGE k 0
  999 WITHSCORES`; stream `XREVRANGE k + - COUNT 1000`; anything else `TYPE k`. `Load more` continues from
  the cursor or window the page left and appends to the same result set; the status line says `<shown> of
  <total>`, the total from `HLEN`/`SCARD`/`LLEN`/`ZCARD`/`XLEN`.

### Interfaces: connections, table tabs, look, Redis (fixed)

```rust
// ui/icons.rs — Phosphor codepoints; the only symbol glyphs the UI uses
pub const STAR: &str = "\u{E46A}";  /* … one const per icon in use … */
pub const ALL: &[&str];             // every const above, for the glyph test

// ui/theme.rs
pub fn fonts() -> egui::FontDefinitions;   // Phosphor first in both families, then Inter (proportional) / JetBrains Mono (monospace)
pub fn apply_style(style: &mut egui::Style);
pub fn install(ctx: &egui::Context);       // fonts() + apply_style, once at start
/// A rounded label with a fill tinted from `color` and text readable on it.
pub fn pill(ui: &mut egui::Ui, text: &str, color: egui::Color32) -> egui::Response;

// store/profiles.rs (schema v3 in store/db.rs: profiles.color, profiles.kind, tabs.profile_id)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Kind { #[default] Mssql, Redis }
impl Kind { pub fn label(self) -> &'static str; /* "mssql", "redis" */ pub fn parse(s: &str) -> Option<Self>; }
// Profile gains `pub kind: Kind` and `pub color: Option<[u8; 3]>` (None = environment default)
// store/tabs.rs: SavedTab gains `pub profile_id: Option<i64>`

// ui/profiles.rs
pub fn environment_color(env: Environment) -> egui::Color32;   // the defaults above
pub fn profile_color(profile: &Profile) -> egui::Color32;      // color, else environment_color
pub struct ProfileForm { /* private */ }                        // the edit form, shown as a modal window
pub enum FormAction { Save { profile: Profile, password: Option<String> }, Cancel }
impl ProfileForm { pub fn new(profile: Profile) -> Self; pub fn show(&mut self, ctx: &egui::Context) -> Option<FormAction>; }

// model/sort.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind { Text, Number, Date, Bit, Other }
pub fn value_kind(type_name: &str) -> ValueKind;               // case-insensitive, ignores "(n)" suffixes
/// Row order of `rs` sorted on `col`: stable; NULL first ascending, last descending.
pub fn sort_order(rs: &ResultSet, col: usize, kind: ValueKind, descending: bool) -> Vec<u32>;

// sql/table_query.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterOp { Like, Equals, NotEquals, AtLeast, AtMost, IsNull, IsNotNull }
#[derive(Clone, Debug, PartialEq)]
pub struct Filter { pub column: String, pub kind: ValueKind, pub op: FilterOp, pub value: String }
impl Filter {
    pub fn new(column: &str, type_name: &str) -> Self;                       // the type's default operator, empty value
    pub fn on_value(column: &str, type_name: &str, value: Option<&str>, exclude: bool) -> Self;
    /// The predicate, e.g. `[name] LIKE N'%ab''c%'`; Ok(None) for an empty value of a valued operator.
    pub fn predicate(&self) -> Result<Option<String>, String>;
}
#[derive(Clone, Debug, PartialEq)]
pub struct TableQuery { pub database: String, pub schema: String, pub table: String, pub top: u32,
                        pub filters: Vec<Filter>, pub order: Option<(String, bool)> }  // (column, descending)
impl TableQuery {
    pub fn new(database: &str, schema: &str, table: &str) -> Self;         // top 1000, no filters, no order
    /// `SELECT TOP (n) * FROM [db].[s].[t] WHERE p1 AND p2 ORDER BY [c] DESC;`
    pub fn sql(&self) -> Result<String, String>;
    pub fn cycle_order(&mut self, column: &str);                            // asc → desc → off; another column starts asc
}

// ui/grid.rs (show_grid changes)
pub struct GridView<'a> { pub order: Option<&'a [u32]>, pub sorted: Option<(usize, bool)>, pub filterable: bool,
                         pub extent: Option<Selection>, pub open: Option<usize>, pub links: &'a [GridLink],
                         pub changed: &'a [(usize, usize)], pub formats: CellFormat, pub weak: Option<usize>,
                         pub documents: bool }
pub enum GridAction { Sort(usize), FilterColumn(usize), FilterValue { col: usize, row: usize, exclude: bool } } // row = source row
/// `Selection.row` is a display row; the caller maps it through `order`.
pub fn show_grid(ui: &mut egui::Ui, rs: &ResultSet, widths: &mut [f32], selected: Option<Selection>,
                 view: &GridView<'_>, forms: &mut Forms) -> (Option<Selection>, Option<GridAction>);
// model/export.rs: export gains `order: Option<&[u32]>` after `rows`; `rows` counts display rows

// ui/filter_bar.rs
pub enum FilterBarAction { Apply, Remove(usize), Clear }
/// Chips of `filters`; `focus` = index of the chip whose value box takes the keyboard this frame.
pub fn show_filter_bar(ui: &mut egui::Ui, filters: &mut [Filter], focus: Option<usize>) -> Option<FilterBarAction>;

// ui/tabs.rs (changes)
// Tab gains `pub profile_id: Option<i64>`, `pub table: Option<TableQuery>`, `pub key: Option<String>` (Redis key tab),
//           `pub order: Option<(usize, bool, Vec<u32>)>` (local sort: column, descending, permutation)
impl Tabs {
    pub fn add_for(&mut self, profile_id: Option<i64>) -> usize;
    /// Focuses the tab of this table on this profile, else adds one titled `schema.table`; returns its index.
    pub fn open_table(&mut self, profile_id: i64, query: TableQuery) -> usize;
    pub fn open_key(&mut self, profile_id: i64, key: &str) -> usize;
    pub fn start(&mut self, profile_id: i64, query_id: u64);                  // marks the ACTIVE tab
    pub fn running(&mut self, profile_id: i64, query_id: u64) -> Option<&mut Tab>;
    pub fn finish(&mut self, profile_id: i64);
    pub fn disconnected(&mut self, profile_id: i64);                          // ends its running tab, keeps results
}

// ui/explorer.rs: ExplorerAction gains `OpenTable { database: String, schema: String, name: String }`;
// a table or view row: arrow toggles the columns, a click on the name sends OpenTable.

// ui/link.rs — one open connection
pub struct Link {   // Backend: see "Interfaces: engines"
    pub profile: Profile,                     // password cleared
    pub backend: Backend, pub session: Session, pub explorer: Explorer, pub keys: KeyTree, pub indices: IndexTree,
    pub favorites: BTreeMap<String, Vec<TableRef>>, pub confirm_writes: BTreeMap<String, bool>,
    pub catalog: HashMap<DbKey, Vec<CatalogObject>>, pub catalog_pending: Option<DbKey>,
    pub override_on: bool, pub cancelling: bool,
}
impl Link {
    pub fn events(&self) -> &std::sync::mpsc::Receiver<Event>;
    pub fn cancel_flag(&self) -> &std::sync::Arc<std::sync::atomic::AtomicBool>;
}

// ui/conn_tree.rs
pub enum TreeAction { Connect(i64), Disconnect(i64), NewQuery(i64), New { folder: String }, Edit(i64),
                      Duplicate(i64), Delete(i64), Export(Vec<i64>),
                      Tree { profile_id: i64, ask: TreeAsk } }
/// The saved-connections panel: folders → profiles, an open profile showing its object tree (SQL)
/// or key tree (Redis) below its row. It keeps its grouped, sorted listing between frames and
/// lays out only the rows its viewport shows.
pub struct Panel { /* listing: folders of profiles, rebuilt when the filter or the profiles change */ }
impl Panel {
    /// One frame: `ctx` is what the app hands the panel, `look` how every object tree is drawn;
    /// returns what the rows asked the app to do.
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: Ctx<'_>, look: &mut TreeLook<'_>) -> Vec<TreeAction>;
}
/// What the panel is given to draw one frame: `profiles` and the `revision` they were read at, the
/// open `links` — each carrying the database it is on — the `filter` box, and why a connection
/// `failed`.
pub struct Ctx<'a> { .. }

// kv/command.rs
/// One redis-cli line into arguments: whitespace splits, "…" (with \" \\ \n \t \xHH escapes) and '…' quote.
pub fn parse_line(line: &str) -> Result<Vec<String>, String>;
/// An argument as `parse_line` reads it back: bare when safe, else double-quoted with escapes.
pub fn quote_arg(arg: &str) -> String;

// kv/readonly.rs
pub fn check_read_only(args: &[String]) -> Result<(), crate::sql::readonly::Refused>;   // command name case-insensitive

// kv/reply.rs
/// The reply of `args` as a table: scalars one cell `value`; HGETALL/CONFIG GET pairs `field`,`value`;
/// … WITHSCORES `member`,`score`; XRANGE `id`,`field`,`value`; other arrays `#`,`value`; nested as text; nil NULL.
pub fn shape(args: &[String], reply: &redis::Value) -> ResultSet;
pub fn view_command(key: &str, kind: &str, from: &KeyCursor) -> String;  // one bounded page; kind = TYPE reply
/// The value read of a string: `GET` whole up to `MAX_VALUE_BYTES`, else `GETRANGE k 0 <that-1>`.
pub fn string_read(key: &str, size: u64) -> String;
/// What the key of `kind` holds: `STRLEN`/`HLEN`/`SCARD`/`LLEN`/`ZCARD`/`XLEN`; None with no count to give.
pub fn length_command(key: &str, kind: &str) -> Option<String>;
/// Where the page after this one starts; None when the value is read to its end.
pub fn next_page(kind: &str, from: &KeyCursor, reply: &redis::Value, total: Option<u64>, entries: u64) -> Option<KeyCursor>;
pub const PAGE_ENTRIES: usize = 1_000;      // entries one page holds
pub const MAX_VALUE_BYTES: u64 = 1 << 20;   // bytes of a string value one read takes

// kv/protocol.rs
/// Where a paged read of one key starts: first page, scan cursor, index window, or below a stream id.
pub enum KeyCursor { Start, Scan(u64), Index(u64), Stream(String) }
pub struct KvConfig { pub host: String, pub port: u16, pub user: String, pub password: String, pub db: i64,
                      pub tls: bool, pub insecure: bool, pub read_only: bool }   // Debug prints password as ***
impl KvConfig { pub fn from_conn(cfg: &ConnConfig) -> Result<Self, String>; pub fn url(&self) -> String; }
pub enum KvCommand { Connect(KvConfig),
                     ReadKey { query_id: u64, key: String, kind: String, from: KeyCursor },
                     Execute { query_id: u64, script: String, allow_write: bool },
                     Scan { request_id: u64, prefix: String }, Disconnect, Shutdown }
// db/protocol.rs Event gains:
//   KeysScanned { request_id: u64, prefix: String, keys: Vec<Item> /* name = key, detail = TYPE */, complete: bool }
//   ScanFailed { request_id: u64, prefix: String, message: String }
//   KeyPage { query_id: u64, entries: u64, total: Option<u64>, next: Option<KeyCursor> }  // paging of a key tab

// kv/worker.rs
pub struct KvHandle { pub commands: Sender<KvCommand>, pub events: Receiver<Event>, pub cancel: Arc<AtomicBool> }
pub fn spawn(notify: impl Fn() + Send + 'static) -> KvHandle;

// ui/key_tree.rs
pub enum KeyNode { Folder { name: String, prefix: String, count: usize }, Key { name: String, key: String, kind: String } }
/// Children of `prefix` among `keys` (sorted, folders first): the part after `prefix` up to the next ':'.
pub fn children(keys: &[Item], prefix: &str) -> Vec<KeyNode>;
pub struct KeyTree { /* private: keys per scanned prefix, pending */ }
impl KeyTree { pub fn new() -> Self; pub fn reset(&mut self); pub fn request(&mut self, prefix: &str) -> Option<KvCommand>;
               pub fn apply(&mut self, ev: &Event) -> bool; pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<KeyTreeAction>; }
pub enum KeyTreeAction { Send(KvCommand), Open(String) }
```

## Engines, Elasticsearch, test suites

### Engines

An engine is a kind of datasource. `engine::Kind` is a closed enum (`Mssql`, `Redis`, `Elastic`); every
engine difference the app asks about is a method on `Kind` (`caps`, `default_port`, `check_read_only`,
labels), so a branch on "is this Redis" does not exist: code asks `kind.caps().explain`, and a new variant
makes the compiler list every place that must answer for it. Engine-specific commands (explore, scan, list
indices) are sent only from `ui/link.rs`; a command an engine cannot run fails the tab with
`"<what> is not available on <engine>"` instead of being dropped.

| | SQL Server | Redis | Elasticsearch |
|---|---|---|---|
| thread | `db::worker` (tokio, tiberius) | `kv::worker` (redis) | `es::worker` (ureq) |
| script | T-SQL batches | one redis-cli command per line | Kibana Dev Tools console requests |
| read-only gate | `sql::readonly` + rollback backstop | `kv::readonly` allow list | `es::readonly` allow list on (method, endpoint) |
| tree | `Explorer` (databases → schemas → objects) | `KeyTree` (`:` folders) | `IndexTree` (indices, aliases → fields) |
| click in tree | table tab (`TableQuery`) | key tab (`view_command`) | index tab (`GET /<index>/_search`, size 1000) |
| default port | 1433 | 6379 | 9200 |
| caps on | explain, ai, completion, palette, databases, catalog, table_tabs | — | — |

### Elasticsearch (`src/es/`)

A profile of kind `elasticsearch` uses host (a bare host, or a full `http(s)://host[:port][/prefix]` URL
which then wins over port and `encrypt`), port, `encrypt` (→ `https`), `trust_cert` (→ no certificate
check), user + password (keychain) for basic auth, or an empty user with a password = an API key
(`Authorization: ApiKey <password>`), database = default index (optional, shown in the bar), `read_only`.
`DbKey`: `server_name` = the base URL, `database` = the default index or empty. AI, Explain, completion and
the palette are off for Elasticsearch tabs.

- A tab's script is Dev Tools console text: a line `METHOD path` at column 0 starts a request, the lines up to
  the next request line are its JSON (or NDJSON) body; `#` and `//` lines outside a body are comments. Each
  request runs in order; each response becomes result sets through `es::reply::shape`.
- **Read-only** (`es::readonly::check_read_only`, on the worker, per request, before it is sent) is an allow
  list on method and endpoint and fails closed. The path is percent-decoded, `//` collapsed, query string
  split off; a `..` segment is refused. The endpoint is the path from its first segment that starts with `_`
  (index names cannot start with `_`); the part before it (index names, patterns, comma lists) is free.
  - GET, HEAD or POST: `_search`, `_msearch`, `_count`, `_mget`, `_explain/<id>`, `_validate/query`,
    `_field_caps`, `_terms_enum`, `_search/template`, `_msearch/template`, `_render/template`,
    `_termvectors[/<id>]`, `_mtermvectors`, `_analyze`, `_sql`, `_sql/translate`, `_query` (ES|QL), `_rank_eval`.
  - GET or HEAD only: the root `/`, an index path without endpoint (`/orders`), and endpoints whose first
    segment is `_doc`, `_source`, `_mapping`, `_settings`, `_alias`, `_aliases`, `_cat`, `_cluster`, `_nodes`,
    `_stats`, `_segments`, `_recovery`, `_shard_stores`, `_data_stream`, `_index_template`, `_template`,
    `_component_template`, `_ingest`, `_snapshot`, `_tasks`, `_resolve`, `_license`, `_xpack`, `_health_report`,
    `_remote`; and exactly `_security/_authenticate`.
  - Refused: PUT, DELETE, PATCH; everything not listed, explicitly `_bulk`, `_update_by_query`,
    `_delete_by_query`, `_reindex`, `_update`, `_create`, `_flush`, `_refresh`, `_cache/clear`, `_forcemerge`,
    `_open`, `_close`, `_rollover`, `_async_search`, `_pit`, `_search/scroll`, `_sql/close`, `_query/async`;
    and any request with a `scroll` query parameter (scroll contexts are server-side state).
  The single-use override and confirm-before-write work as for SQL (the classifier is this function on every
  request of the script; text that does not parse counts as a write).
- `_cat/*` requests get `format=json` added when the query has no `format`. Responses over 64 MiB are refused
  with a message (protects the UI's memory). A non-2xx response fails the query with `error.type: reason`
  (or the status and the first 300 bytes of the body).
- Index tree: `GET /_cat/indices?format=json&h=index,health,docs.count&s=index` and
  `GET /_cat/aliases?format=json&h=alias,index`; names starting with `.` are hidden. Expanding an index loads
  its fields from `GET /<index>/_mapping` (dotted paths through `properties`, type as detail).

### Test suites

- **Unit tests** (`cargo test`): inline `#[cfg(test)]`, as everywhere.
- **Live tests** (`tests/live*.rs`, `#[ignore]`): one per engine, env `MSSQL_TEST_*`, `REDIS_TEST_*`,
  `ES_TEST_HOST`/`ES_TEST_PORT`/`ES_TEST_PASSWORD` (user `elastic`).
- **Fixtures**: `examples/seed_fixtures.rs` loads the business demo data (SQL `demo_shop`, Redis `shop:*` keys,
  ES `shop-customers`/`shop-orders-2026` + alias `shop-orders`) into the local test servers named by the same
  env vars. It refuses any host that is not loopback and port 1433, and only drops what it creates.
- **UAT** (`tests/uat/`, `#[ignore]`): business scenarios through the real `App` in an `egui_kittest`
  harness: clicks and typing by accessible label, assertions on what the accessibility tree shows (labels,
  values, row counts in the status line), on the seeded data. The app runs on a temporary store and a
  keychain stand-in (`App::with_env`), never on the user's store or OS keychain. Every scenario step renders
  a screenshot to `target/uat/<scenario>/<nn>-<step>.png` as evidence; screenshots are not compared.
  Every icon-only button has an accessible name (`ui::theme::icon_button`), which is also what UAT clicks.
- **Performance** (`examples/perf_core.rs`, `examples/perf_frames.rs`, release): scenarios print one JSON line
  each (`{"scenario", "n", "median_ms", "p95_ms", "max_ms", "budget_ms"}`) and a table; no wall-time assert
  runs in `cargo test`. Output is kept outside the repo.

### Interfaces: engines, Elasticsearch, test seam (fixed)

```rust
// engine/mod.rs — Kind moves here from store/profiles.rs (which re-exports it: `pub use crate::engine::Kind;`)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Kind { #[default] Mssql, Redis, Elastic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps { pub explain: bool, pub ai: bool, pub completion: bool, pub palette: bool,
                  pub databases: bool, pub catalog: bool, pub table_tabs: bool }
impl Kind {
    pub const ALL: [Kind; 3];
    pub fn label(self) -> &'static str;          // stored text: "mssql", "redis", "elasticsearch"
    pub fn parse(s: &str) -> Option<Self>;
    pub fn display(self) -> &'static str;        // "SQL Server", "Redis", "Elasticsearch"
    pub fn caps(self) -> Caps;                   // table above
    pub fn default_port(self) -> u16;            // 1433, 6379, 9200
    /// Ok when every statement / command / request of `script` only reads (the run gate's classifier).
    pub fn check_read_only(self, script: &str) -> Result<(), crate::sql::readonly::Refused>;
}
// ui/run_gate.rs: `pub fn decide(kind: Kind, script: &str, read_only: bool, override_on: bool, confirm_writes: bool) -> Gate`
// replaces `decide` + `decide_kv`.

// ui/link.rs
pub enum Backend { Sql(WorkerHandle), Kv(KvHandle), Es(EsHandle) }
#[derive(Debug, PartialEq, Eq)]
pub struct Unsupported(pub String);            // "<what> is not available on <engine>"
impl Backend {
    pub fn kind(&self) -> Kind;
    pub fn events(&self) -> &Receiver<Event>;
    pub fn cancel_flag(&self) -> &Arc<AtomicBool>;
    pub fn connect(&self, cfg: &ConnConfig) -> Result<(), Unsupported>;   // builds the engine's config; a bad
                                                                           // config is the engine's ConnectFailed
    pub fn execute(&self, query_id: u64, script: String, allow_write: bool);
    pub fn disconnect(&self);
    pub fn shutdown(&self);
}

// ui/app.rs — test seam
pub struct Keychain { pub password: fn(i64) -> Result<Option<String>, SecretError>,
                      pub set_password: fn(i64, &str) -> Result<(), SecretError>,
                      pub delete_password: fn(i64) -> Result<(), SecretError> }   // Default = the OS keychain
impl App {
    /// The app on `store` and `keychain`, its threads asking `ctx` for a repaint; installs the theme.
    /// `App::new` is this with the default store file and the OS keychain.
    pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> Self;
}
// ui/theme.rs
/// A button showing only `icon`, named `name` for screen readers and tests, with `name` as hover text.
pub fn icon_button(ui: &mut egui::Ui, icon: &str, name: &str) -> egui::Response;

// es/console.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method { Get, Head, Post, Put, Delete, Patch }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EsRequest { pub method: Method, pub path: String /* starts with '/', query string kept */,
                       pub body: Option<String> }
pub fn parse_console(text: &str) -> Result<Vec<EsRequest>, String>;

// es/readonly.rs
pub fn check_read_only(req: &EsRequest) -> Result<(), crate::sql::readonly::Refused>;

// es/reply.rs
/// The JSON response to `req` as result sets (see "Elasticsearch"): hits, one set per aggregation, `_cat`
/// arrays, SQL / ES|QL columnar answers, else `path`,`value` leaves.
pub fn shape(req: &EsRequest, body: &serde_json::Value) -> Vec<ResultSet>;
// model/sort.rs value_kind also maps ES types: long integer short byte double float half_float scaled_float
// unsigned_long → Number; keyword text wildcard constant_keyword match_only_text → Text; date date_nanos →
// Date; boolean → Bit.

// es/protocol.rs
pub struct EsConfig { pub base_url: String, pub auth: Option<String> /* full Authorization header value */,
                      pub insecure: bool, pub read_only: bool, pub default_index: String }  // Debug: auth as ***
impl EsConfig { pub fn from_conn(cfg: &ConnConfig) -> Self; }
pub enum EsCommand { Connect(EsConfig), Execute { query_id: u64, script: String, allow_write: bool },
                     ListIndices { request_id: u64 }, ListFields { request_id: u64, index: String },
                     Disconnect, Shutdown }
// db/protocol.rs Event gains:
//   EsListed { request_id: u64, index: Option<String> /* None = indices, Some = its fields */, items: Vec<Item> }
//   EsListFailed { request_id: u64, index: Option<String>, message: String }
// Item for an index: name = index or alias, detail = "index · <docs> docs · <health>" / "alias → <index>";
// for a field: name = dotted path, detail = mapping type.

// es/worker.rs
pub struct EsHandle { pub commands: Sender<EsCommand>, pub events: Receiver<Event>, pub cancel: Arc<AtomicBool> }
pub fn spawn(notify: impl Fn() + Send + 'static) -> EsHandle;
// Connected { server: "Elasticsearch <version.number>" } (or "OpenSearch …" when version.distribution says so)

// ui/index_tree.rs
pub struct IndexTree { /* private */ }
pub enum IndexTreeAction { Send(EsCommand), Open(String) }   // Open(index or alias)
impl IndexTree { pub fn new() -> Self; pub fn reset(&mut self); pub fn request(&mut self) -> Option<EsCommand>;
                 pub fn apply(&mut self, ev: &Event) -> bool; pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<IndexTreeAction>; }
// ui/tabs.rs: Tab gains `pub index: Option<String>`;
// Tabs::open_index(profile_id, index) -> usize: reuses that profile's tab of the index, else adds one titled
// the index with `GET /<index>/_search` + body `{"size": 1000, "query": {"match_all": {}}}`.

// pulsar/console.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method { Get, Head, Post, Put, Delete }
impl Method { pub fn name(self) -> &'static str; pub fn parse(word: &str) -> Option<Self>; }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PulsarRequest { pub method: Method, pub path: String /* starts with '/', query string kept */ }
/// One `METHOD path` per line, `#` and `//` comments skipped; a Pulsar read never carries a body, so
/// text that is not a request line names its line.
pub fn parse_console(text: &str) -> Result<Vec<PulsarRequest>, String>;

// pulsar/readonly.rs
/// The gate: Ok when `req` is a GET on an entry of the allow list (analysis §4, 15 calls) carrying only
/// that entry's query keys. Path and query keys are percent-decoded before they are judged; anything the
/// list does not name is refused. No override exists for a Pulsar connection.
pub fn check(req: &PulsarRequest) -> Result<(), crate::sql::readonly::Refused>;

// pulsar/protocol.rs
pub struct PulsarConfig { pub base_url: String, pub tenant: String, pub namespace: String,
                          pub issuer_url: String, pub client_id: String, pub client_secret: String,
                          pub audience: String, pub insecure: bool }  // Debug: client_secret as ***
impl PulsarConfig { pub fn from_conn(cfg: &ConnConfig) -> Self; pub fn service_account(&self) -> bool;
                    pub fn scope(&self) -> String; }  // "tenant/namespace" | "tenant" | ""
/// Not `Debug`: a derived one would print the client secret.
pub enum PulsarCommand { Connect(PulsarConfig), Execute { query_id: u64, script: String }, Disconnect, Shutdown }

// pulsar/token.rs
/// An access token and the moment it is minted again; its value is never formatted (`Debug` prints `***`).
pub struct Token { /* private */ }
impl Token { pub fn usable(&self, now: Instant) -> bool; pub fn header(&self) -> String; }  // "Bearer …"
/// `POST <issuer>/access_token`, form `grant_type=client_credentials&audience=…`, the client id and
/// secret as basic auth. No `expires_in` → 300 s; a lifetime above 86 400 s is clamped to it; a token
/// shorter than twice the renew window renews at half its lifetime.
pub fn mint(agent: &ureq::Agent, config: &PulsarConfig) -> Result<Token, String>;

// pulsar/reply.rs
/// A broker's JSON as result sets: one row per object of a top-level array, one `value` column per name
/// of a list of names, `path`,`value` leaves for an object, one cell for a bare value.
pub fn shape(body: &serde_json::Value) -> Vec<ResultSet>;

// pulsar/worker.rs
pub struct PulsarHandle { pub commands: Sender<PulsarCommand>, pub events: Receiver<Event>,
                          pub cancel: Arc<AtomicBool> }
pub fn spawn(notify: impl Fn() + Send + 'static) -> PulsarHandle;
// Connected { server: "Pulsar <version>" } from GET /admin/v2/brokers/version; test_connect gives the same.
// Every request goes through readonly::check before a socket is opened, and the agent follows no redirect.
// A 401 mints one fresh token and retries once; a second 401 fails the query.
```

## Point-and-click search, server health, install

### Elasticsearch without writing DSL

Clicking an index opens an **index tab**: a search box, filter chips per field and server-side sort, like a
table tab. The tab holds an `es::index_query::IndexQuery`; the console request it generates is written into
the editor (the user sees and learns the DSL) and run. Typing over it turns the tab into a free console tab.

- Field types come from the index mapping (`ListFields`, asked when the tab opens and kept per link). They
  pick the operators and the query clause:

| ES type | default chip | Like (contains) | Equals / NotEquals | AtLeast / AtMost | IsNull / IsNotNull |
|---|---|---|---|---|---|
| `text`, `match_only_text` | contains | `match` (`operator: and`) | `match_phrase` | — | `exists` |
| `keyword`, `constant_keyword`, `wildcard` | contains | `wildcard` `*v*`, `case_insensitive` | `term` | — | `exists` |
| numbers | = | — | `term` | `range` gte / lte | `exists` |
| `date`, `date_nanos` | ≥ | — | `term` | `range` gte / lte | `exists` |
| `boolean` | = true | — | `term` | — | `exists` |
| other | = | — | `term` | — | `exists` |

  Clauses go in `bool.filter` (NotEquals and IsNull in `bool.must_not`); the search box text goes in
  `simple_query_string` (`fields: ["*"]`, `default_operator: and`, `lenient: true`) in `bool.must`.
  Values are JSON strings built with `serde_json` (never spliced text); numbers are checked like SQL filters.
- Header click sorts on the server: `sort: [{"<field>": "asc"|"desc"}]`; a `text` field sorts on its
  `<field>.keyword` sub-field when the mapping has one, else the click says
  `"<field>" is full text and cannot be sorted`. The cell menu's Filter on this value / Exclude work as in
  table tabs. Size 1000, `track_total_hits: true` (the status line shows the total).

### Server health

A small pill at the right of the connection bar shows the worst level of the active link's health
(`ok` green, `warn` amber, `bad` red, `?` grey) and one short figure; a click opens the list. The app asks
every open link for health on connect and every 60 s (setting `Server health`, default on). Health
requests are fixed reads that bypass the read-only gate like catalog queries; each figure that needs a
permission the login lacks shows `n/a (needs …)` instead of failing the rest.

| Engine | Figures (source) | Levels |
|---|---|---|
| SQL Server | uptime (`sys.dm_os_sys_info.sqlserver_start_time`); free space per volume of the database files (`sys.master_files` × `sys.dm_os_volume_stats`); data size (`sys.database_files`); log size and used % (`sys.dm_db_log_space_usage`); recovery model and `log_reuse_wait_desc` (`sys.databases`); last full and last log backup (`msdb.dbo.backupset`); blocked requests (`sys.dm_exec_requests.blocking_session_id <> 0`); memory in use (`sys.dm_os_process_memory`) | volume free < 20 % warn, < 10 % bad; log used > 80 % warn, > 95 % bad; `FULL` recovery and no log backup in 24 h warn; blocked > 0 warn |
| Redis | `INFO`: used_memory / maxmemory, fragmentation, connected and blocked clients, uptime, rdb/aof last status, keys per db, evicted keys, role | memory > 80 % of maxmemory warn, > 95 % bad; last save or AOF write `err` bad; blocked clients > 0 warn |
| Elasticsearch | `_cluster/health` (status, nodes, unassigned shards); `_cat/allocation?format=json&bytes=b` (disk % per node); `_nodes/stats/jvm` (heap used %) | status yellow warn, red bad; disk > 85 % warn, > 90 % bad; heap > 75 % warn, > 90 % bad |

### Install and platforms

- Targets: macOS (arm64, x86_64), Linux x86_64 (also under WSL2 with WSLg), Windows x86_64 (native).
  Release artifacts come from `.github/workflows/release.yml` on a `v*` tag: `osprey-<version>-<target>`
  archives (macOS `.app` zipped, Linux tar.gz with a `.desktop` file, Windows zip with the `.exe`).
  `.github/workflows/ci.yml` runs fmt, clippy and tests on the three OSes.
- `install.sh` (macOS, Linux, WSL) and `install.ps1` (Windows) fetch the latest release of the repo given in
  `OSPREY_REPO` (`owner/name`) into the user's own program dir (no admin rights) and add a launcher.
- Secrets: macOS Keychain, Windows Credential Manager, Linux Secret Service. Where the keychain cannot be
  reached (WSL without a Secret Service), the app says so once, asks the password when a profile connects
  and keeps it in memory for the session only; it never falls back to a file.

### Interfaces: search, health, install (fixed)

```rust
// es/index_query.rs
#[derive(Clone, Debug, PartialEq)]
pub struct IndexQuery { pub index: String, pub search: String, pub filters: Vec<Filter>,
                        pub order: Option<(String, bool)>, pub size: u32 }   // Filter from sql::table_query
impl IndexQuery {
    pub fn new(index: &str) -> Self;                                   // size 1000, nothing else
    /// The console request (`GET /<index>/_search` + JSON body); `types` = field → ES mapping type.
    pub fn console(&self, types: &BTreeMap<String, String>) -> Result<String, String>;
    pub fn cycle_order(&mut self, field: &str);                         // asc → desc → off
}
/// The operators a chip offers for an ES mapping type, default first.
pub fn operators(es_type: &str) -> &'static [FilterOp];
// ui/filter_bar.rs: show_filter_bar gains `search: Option<&mut String>` (a search box before the chips;
// Enter in it is Apply).
// ui/tabs.rs: Tab.index: Option<IndexQuery>; Tabs::open_index(profile_id, index) builds IndexQuery::new.
// ui/index_tree.rs: IndexTree::fields(&self, index: &str) -> Option<&[Item]> (loaded mapping, dotted names).

// engine/health.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level { Ok, Unknown, Warn, Bad }                  // ordered by severity for "worst"
#[derive(Clone, Debug, PartialEq)]
pub struct HealthItem { pub label: String, pub value: String, pub level: Level }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Health { pub items: Vec<HealthItem>, pub headline: String /* e.g. "disk 72 % free" */ }
impl Health { pub fn worst(&self) -> Level; }
pub fn bytes(n: u64) -> String;                             // "1,4 GB" style, binary units
// db/protocol.rs: Command::Health; kv: KvCommand::Health; es: EsCommand::Health;
// Event::Health(Health) and Event::HealthFailed(String).
// db/health.rs, kv/health.rs, es/health.rs: the engine's queries plus a pure `assess(..) -> Health`.
// ui/link.rs: Backend::health(&self); ui/health_widget.rs: `pub fn show_health(ui, Option<&Health>) -> Response`.
```

## DBA tools, diagnostics, editor and grid helpers

### Diagnostic library

DBA views (activity, blocking, locks, waits, open transactions, index usage, missing indexes, top queries,
Query Store, jobs, deadlocks, database properties; Redis slow log, clients, command stats; Elasticsearch
shards, allocation, index details) are **bundled diagnostic scripts**, not bespoke screens. A script is a file
`diagnostics/<engine>/<name>.<sql|redis|es>` compiled in with `include_str!`, plus any file the user drops in
`<data dir>/diagnostics/<engine>/`. A header in comment lines describes it:

```
-- title: Blocking chains          (# for redis and es scripts)
-- engine: mssql                   mssql | redis | elasticsearch
-- needs: VIEW SERVER STATE        shown when the server refuses (errors 297, 300, 229) — optional
-- delta-key: wait_type            optional: Compare with previous run diffs numeric columns by this key
```

- The palette lists `Diagnostics: <title>` for the active tab's engine; choosing one opens a tab bound to
  that profile, titled after the script, with its text, and runs it **through the normal run gate**: every
  bundled script must pass `Kind::check_read_only` (a unit test enforces it), so diagnostics work on
  read-only connections without the override. User scripts get no exemption.
- A permission error names the header's `needs`. Scripts mark the app's own session (`@@SPID`) in a
  column `is_me`; the backstop transaction of a read-only run is the app's own.
- A result tab can refresh itself every 10, 30 or 60 s (never faster); a hidden tab or a failed run stops
  it; cells that changed since the previous run are highlighted for one cycle. With a `delta-key`, the tab
  offers `Compare with previous run`: numeric columns become the difference per key and per second.
- Writes stay outside: Kill session sends `KILL <id>` through the gate (read-only needs the single-use
  override) after a confirm dialog naming session, login, host, open transactions and statement; the app
  never kills its own session. Forcing a Query Store plan or creating an index is copy-only text.

### Plans

The plan view also: lists the showplan's missing-index groups (impact, generated `CREATE INDEX` with equality,
then inequality columns, then `INCLUDE`; copy only), warning badges per operator (`PlanAffectingConvert`,
`SpillToTempDb`, `NoJoinPredicate`, `ColumnsWithNoStatistics`, `MemoryGrantWarning`) and an
estimated-versus-actual skew flag (actual plans only, ratio ≥ 10×). Plans save to and open from `.sqlplan`
files (the XML as received; opening needs no connection); two plans compare side by side. "Explain with AI"
sends a compact plan summary without row data and with literals masked, obeying the profile's local-only rule.

### Messages

With the vendored tiberius patch (T-13) the SQL worker forwards what the server says besides rows:
`Event::Info { query_id: u64, message: String }` (PRINT, RAISERROR below severity 11, `STATISTICS IO/TIME`
lines) and `Event::StatementDone { query_id: u64, rows: u64 }` (one per DONE/DONEINPROC with a count); every
error of a batch arrives, the first one fails the query. `Tab` gains `pub messages: Vec<TabMessage>`
(`enum TabMessage { Info(String), RowsAffected(u64), Error(String) }`), cleared when the tab runs; a
`Messages` results tab lists them in order.

### Row limit

A query stops reading at the **row limit** (setting, default 100 000 rows per run, 0 = no limit). The SQL worker
does not cancel at the limit: it **pauses** — it stops reading the result stream (the server waits on TCP
backpressure) and sends `Event::Paused { query_id, rows }`. The tab shows
`Paused at 100 000 rows — Load 100 000 more · Load all · Stop`. The link stays busy while paused.
- Load more raises the run's allowance by the limit; Load all lifts it; Stop cancels (rows kept, status
  `stopped at N rows`). The allowance is a shared `Arc<AtomicU64>` on the worker handle, like the cancel flag.
- Load all first counts: when the run is one `SELECT` (lexer check: one statement, no `INTO`), the app sends
  `SELECT COUNT_BIG(*) FROM (<select without its ORDER BY>) AS q` on a short-lived second connection with the
  same profile (it passes the read-only gate) and asks `About N rows (M more). Load all?`; when it cannot count
  (several statements, EXEC, CTE that does not wrap), it asks `The total is unknown. Load all?`.
- Redis and Elasticsearch replies are bounded by their commands (`size`, `COUNT`); the limit does not apply.
- Export writes what is loaded; the export dialog says so while a run is paused.

### Editor and grid helpers

Syntax highlighting (SQL, redis-cli, console + JSON) colours visible lines only; snippets expand on Tab;
`?`, `:name` and undeclared `@name` prompt for values (sent as quoted literals, the gate checks the final
text); "Paste with binds" turns a Hibernate/p6spy bind log into runnable SQL; `STATISTICS IO, TIME` messages
become a per-table summary. The grid copies a selection as IN-list, INSERTs, Markdown or JSON, shows
count/distinct/sum/avg/min/max of a selection, filters any result locally (Ctrl+F, off the UI thread, like
local sort), and offers FK navigation in table tabs.

## Tree look and schema marks

Connection tree: every profile row is `colour dot · kind glyph · name · environment pill · lock · plugs`. The
kind glyph is drawn in the normal text colour (the row's hue is the environment's), hover = `Kind::display()`.

| Profile kind | Glyph |
|---|---|
| SQL Server | `FILE_SQL` `\u{ED4E}` |
| Redis | `STACK` `\u{E466}` |
| Elasticsearch | `BINOCULARS` `\u{EA64}` |

SQL object tree: each node label is `[star] glyph name`, one `LayoutJob` in the body font, so row heights stay
`tree_row_height` / `branch_row_height`. Only the glyph is coloured (`theme::tone_color`); names use the text
colour. A branch header takes the glyph and tone of what it holds.

| Node | Glyph | Tone |
|---|---|---|
| database | `DATABASE` | `Keyword` |
| schema | `FOLDER_SIMPLE` `\u{E25A}` | `Variable` |
| table, `Tables` | `TABLE` | `Ident` |
| view, `Views` | `EYE` | `Key` |
| procedure, `Procedures` | `TERMINAL` `\u{E47E}` | `Str` |
| function, `Functions` | `FUNCTION` | `Number` |
| column | none (name, type weak) | — |

Schema marks: one mark per schema, keyed like `favorite_tables` (server name + database), filtered on the
client from the loaded schema list. Database body order: `★ Favorites` (starred tables, also from hidden
schemas), favourite schemas (star in front), the other visible schemas (under a collapsed `Other schemas (n)`
only when a favourite schema exists), a collapsed `Hidden (n)` when n > 0 (menu: `Unhide schema`).

```rust
// src/store/favorites.rs
/// What the user marked a schema as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaMark { Favorite, Hidden }
impl Store {
    /// The marked schemas of every database on `server_name`: database → schema → mark.
    pub fn schema_marks(&self, server_name: &str)
        -> Result<BTreeMap<String, BTreeMap<String, SchemaMark>>, StoreError>;
    /// Marks `schema` in the database of `key`; `None` removes its mark.
    pub fn set_schema_mark(&self, key: &DbKey, schema: &str, mark: Option<SchemaMark>)
        -> Result<(), StoreError>;
}
// src/ui/link.rs, Link:      pub schema_marks: BTreeMap<String, BTreeMap<String, SchemaMark>>,
// src/ui/tree.rs, TreeCtx:   pub schema_marks: &'a BTreeMap<String, BTreeMap<String, SchemaMark>>,
// src/ui/explorer.rs, ExplorerAction:
//     SetSchemaMark { database: String, schema: String, mark: Option<SchemaMark> },
```

Migration 8:

```sql
CREATE TABLE schema_marks (
    server_name TEXT NOT NULL,
    "database"  TEXT NOT NULL,
    "schema"    TEXT NOT NULL,
    mark        TEXT NOT NULL CHECK (mark IN ('favorite', 'hidden')),
    PRIMARY KEY (server_name, "database", "schema")
);
```

## Windows authentication

SQL Server profiles log in with a SQL login or with NTLM (`DOMAIN\user` + domain password): tiberius features
`sspi-rs` (Unix, pure-Rust NTLM; the vendored tiberius takes `sspi 0.23`, as 0.18 clashes with the vault's
`chacha20poly1305`) and `winauth` (Windows). No Kerberos, no single sign-on. A failed login is
never retried without a user click (domain accounts lock out).

```rust
// src/store/profiles.rs
pub enum Auth { None, #[default] Password, /// NTLM as DOMAIN\user, SQL Server only. Windows }
// Auth::Windows.label() == "windows"
// src/conn/config.rs, ConnConfig:
    /// How the login authenticates: `Password` = SQL login, `Windows` = NTLM.
    pub auth: Auth,
```

## Tab bar

Three rows over one flat `Vec<Tab>`: folders with open tabs (`No connection` last), the environments of the
shown tab's folder (pills, `Environment::ALL` order), the tabs of that folder + environment (kind glyph, colour
dot, title). Under it a band in `environment_color` of the shown tab: `PRODUCTION · <profile>`. Clicking a
folder or environment shows its last shown tab (session memory by tab id), else its first.

```rust
// src/ui/tabs.rs
/// What the tab bar needs to know of the profile a tab is bound to.
pub struct TabOwner {
    pub folder: String,          // "" = no folder, shown as "(no folder)"
    pub environment: Environment,
    pub color: egui::Color32,    // profile_color: the tab's dot
    pub kind: Kind,
    pub name: String,
}
impl Tabs {
    pub fn show_bar(&mut self, ui: &mut egui::Ui, owner_of: impl Fn(Option<i64>) -> Option<TabOwner>);
}
```

## Object tree views

One query per database (`Node::Contents`) loads every table, view, procedure and function with schema, kind
and row count (`sys.partitions`, `index_id < 2`); it replaces the schemas + schemas×4 queries. Columns stay
lazy. The filter searches that list (name and `schema.name`), cached as indices. No `Databases` header row.

App setting `tree_view` (`app_settings`): `grouped` (default; kind chips once under the filter, a schema opens
into one list of the lit kinds) or `filtered` (chips with counts per schema row). Chosen via any table, view,
schema or database menu → `View options`. Both draw one flat virtualised list per open schema at
`branch_row_height`. Extras: sticky path (top of the panel), `Recent` above `★ Favorites`, Ctrl+P Alt+Enter
reveals in the tree.

```rust
// src/db/catalog.rs
Node::Contents { database: String }            // children: every object of the database
/// One object of a database as the tree lists it.
pub struct DbObject { pub schema: String, pub name: String, pub kind: ObjectKind, pub rows: Option<u64> }
// src/db/protocol.rs: the answer to Node::Contents carries Vec<DbObject> (same request id flow as children)
// src/store/settings.rs
pub enum TreeView { #[default] Grouped, Filtered }   // labels "grouped" | "filtered"
impl Store { pub fn tree_view(&self) -> Result<TreeView, StoreError>; pub fn set_tree_view(&self, view: TreeView) -> Result<(), StoreError>; }
// src/ui/explorer.rs
ExplorerAction::SetTreeView(TreeView)
// src/store/recents.rs
pub struct RecentObject { pub schema: String, pub name: String, pub last_used: i64, pub uses: u32 }
impl Store {
    /// The recent objects of every database on `server_name`, newest first, at most `limit` per database.
    pub fn recent_objects(&self, server_name: &str, limit: usize) -> Result<BTreeMap<String, Vec<RecentObject>>, StoreError>;
    /// Records one use of `schema`.`name` in the database of `key`, now.
    pub fn touch_object(&self, key: &DbKey, schema: &str, name: &str) -> Result<(), StoreError>;
}
```

Migration 9:

```sql
CREATE TABLE recent_objects (
    server_name TEXT NOT NULL,
    "database"  TEXT NOT NULL,
    "schema"    TEXT NOT NULL,
    name        TEXT NOT NULL,
    last_used   INTEGER NOT NULL,
    uses        INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (server_name, "database", "schema", name)
);
```

## Preferences

Menu `Preferences` right of `File`; every choice applies at once and is saved in `app_settings`. `All settings…`
opens the Settings window (AI, history, row limit, snippets, password storage).

| Group | Entries (default first) |
|---|---|
| Tree | `Grouped view` / `Filtered view`; `Sticky path` on; `Row counts` on; `Recent` on |
| Text size | `Normal` / `Compact` / `Big` |
| Grid | Numbers `1234.56` / `1,234.56` / `1.234,56`; Dates `2026-11-16` / `16/11/2026`; NULL `NULL` / `∅` / empty |
| Editor | Font size `Normal` / `Small` / `Big`; `Line numbers` on; `Wrap lines` off; Tab width `4` / `2` / `8` |
| Start | `Reconnect at start` on |

```rust
// src/store/settings.rs
/// Everything the Preferences menu sets.
pub struct Preferences { pub tree_view: TreeView, pub sticky_path: bool, pub row_counts: bool, pub recent: bool,
    pub text_size: TextSize, pub numbers: NumberFormat, pub dates: DateFormat, pub null: NullDisplay,
    pub editor: EditorPrefs, pub reconnect_at_start: bool }
impl Store { pub fn preferences(&self) -> Result<Preferences, StoreError>; pub fn set_preferences(&self, p: &Preferences) -> Result<(), StoreError>; }
```

Cards add their fields as they land (Y-29 tree + text size, Y-30 grid, Y-31 editor, Y-32 start); `tree_view`
keeps the key Y-25 wrote.

## Pulsar (`src/pulsar/`)

Admin REST v2 over `ureq`, read-only by an allow list on (method, path, query) that fails closed in the worker;
GET only. Identity: a service account (OAuth2 `client_credentials`: issuer URL, client id, secret in the
credential store, audience `pulsar`), token minted in-app and refreshed before expiry. No binary protocol, no
`pulsar`/`oauth2` crate. Tree: tenant → namespace → topic → partitions/subscriptions. Message browser over
`examinemessage` (never the subscription peek: it can create a subscription). Design and call list:
`~/Agent/ce/mssql-ui/pulsar-analysis.md`. Glyph `BROADCAST` U+E0F2.

## Middle panel

Generated tabs (Redis key, ES index, Pulsar topic) fold their console to a one-line strip; click unfolds it,
typing makes a free console tab. SQL tabs keep the editor. Renders: claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR.

- **Redis key**: header (type, length, TTL countdown from `PTTL`, `MEMORY USAGE`, `OBJECT ENCODING`; one
  pipeline per open/refresh), then a body per type: string = value; hash `field|value`; list `index|value`;
  set `member` (filter = `SSCAN MATCH`); zset `#|member|score` with score bar; stream = timeline (id time,
  union of fields) + `XINFO GROUPS`. Reads are paged, never unbounded: `HSCAN`/`SSCAN` `COUNT 1000`,
  `ZRANGE … REV`/`LRANGE`/`XREVRANGE` windows of 1 000 (zset highest score first), `STRLEN` then `GET` ≤ 1 MiB else `GETRANGE` of 1 MiB; `Load
  more` appends. A folder of hashes opens as one table on demand (≤ 200 keys, `HSCAN … COUNT 100` each).
- **Value view** (`ui::value_view`): bytes/text → JSON tree, epoch (s or ms) with date, hex dump for
  non-UTF-8, else text; ≤ 1 MiB parsed; formatted once per selected cell. Shown in the value pane right of the
  grid (foldable, width in `app_settings`), reused by ES documents and Pulsar payloads.
- **ES index**: grid of hits; nested arrays as `N lines`, objects as `{N fields}` (display only; export and
  copy stay raw); `_index` only across indexes, `_score` only with a scoring clause, `_id` weak last. The
  selected hit shows as a document in the pane (nested arrays as subtables). Columns, filters and sort are
  kept per index in the store (`index_views`).
- **Pulsar topic**: one tab, header (partitions, rates, storage, schema type) and sub-tabs Overview
  (subscriptions with backlog bar and consumers; one `stats` GET on open/refresh), Messages (list + payload
  in the value pane), Schema (definition; payloads decoded by it).

## Pointer and speed search

- Cursor: `theme::apply_style` sets `visuals.interact_cursor = Some(CursorIcon::PointingHand)` (every Button,
  selectable label, menu item, grid header). Every other click-sensing widget (Label with click sense,
  `ui.interact` rect, pill, CollapsingState arrow) goes through `theme::clickable(response) -> Response`
  (`on_hover_cursor(PointingHand)`). A clickable tree row is a Label with `.selectable(false)`: no I-beam.
  Decorative glyphs sense hover only (`theme::glyph`), carets that toggle use `theme::icon_label`. Grid cells
  and row numbers keep the arrow; the column edge keeps `ResizeColumn`; TextEdit keeps `Text`.
- Speed search (SQL object tree): a click in the left panel makes it tree-active (cleared by a click outside
  it). While tree-active and no TextEdit has focus, typed text builds a query; hits are the objects of the
  scope link (the link last clicked in the tree, else the active tab's link), current database first, then
  the other loaded databases, ranked by `palette::rank` (exact > prefix > word start > substring, then name
  length, then name; a `.` matches `schema.name`). Recomputed on query change only. The current hit is shown
  with `Explorer::reveal`; the matched span is drawn on `theme::bracket_fill()`. Enter / F3 / Down = next,
  Shift+Enter / Shift+F3 / Up = previous (wraps); Backspace edits; Esc or an empty query ends it. An overlay
  at the bottom of the panel shows `query  n / m`, or `no match in loaded databases — Ctrl+Shift+F searches
  all`. Databases never expanded are not searched; nothing is loaded per keystroke. The connection filter and
  the per-link filter boxes stay.

## Slow query guard

A table-tab run (`run_table_query`) asks before it runs when the table holds at least `slow_rows` rows
(app setting, default 1 000 000, 0 = off) and neither its sort nor any AND-ed filter can use an index:
the sort column or every filter column leads no rowstore index (`key_ordinal = 1`, not disabled, not
filtered), or the operator is `Like` (`%v%`), `NotEquals` or `IsNotNull`. A clustered columnstore table, an
unknown row count or missing index facts never ask (fail open). Index facts are read once per table tab on
the reading connection when the tab opens; the row count is `DbObject.rows`, else `row_count_query`. The
dialog is `ConfirmKind::Slow`: "This may run long", the table, its row count and the reason; `Run anyway` ·
`Cancel` · checkbox `Don't ask again for this table` (session memory per profile, database, schema, table).
Free query tabs and typed SQL are not guarded.

```rust
// src/sql/slow.rs
/// Why `query` on a table of `rows` rows whose index-leading columns are `leads` may scan it all; None when it can seek, the table is small, or `threshold` is 0.
pub fn slow_reason(query: &TableQuery, rows: Option<u64>, leads: &IndexLeads, threshold: u64) -> Option<String>;
/// The columns that lead a usable rowstore index of one table, and whether it is a clustered columnstore.
pub struct IndexLeads { pub columns: Vec<String>, pub columnstore: bool }
```

## Performance rules

- Cell text is formatted once on the DB thread (`write_cell` into the arena). The UI never formats a
  cell, except the display transform of visible cells when a non-default format is chosen.
- No per-cell or per-row heap allocation on the hot path (`push_cell` appends to the arena).
- Chunks: `max_rows` 2 000, `max_age` 50 ms (first rows reach the screen fast, big results stay cheap).
- The grid renders only visible rows (`TableBuilder … body(|b| b.rows(h, n, …))`); column widths are computed
  once per result set from a sample, not per frame.
- Explorer nodes load once on first expand; the tree draws from the cache. History and favorites load on
  context change or filter change, never per frame.
- Icons render from Phosphor: it is the first font of both families. `assets/fonts/Phosphor.ttf` is subset
  to the private-use range U+E000–U+F8FF (the upstream file also maps a–z, space and `-` for ligatures, which
  would swallow text), so text falls through to Inter / JetBrains Mono, and Inter's own private-use glyphs
  never replace an icon.
- Targets (M-14): ingest 1 000 000 rows × 10 columns through `Batcher` + `ResultSet::append` in < 1 s
  release; memory ≤ text bytes + 4 B/cell + 1 bit/cell.
- Budgets (release, `examples/perf_load.rs`; scenario name in `PERF_ONLY`):

  | Scenario | Budget |
  |---|---|
  | `idle_20_links_50_tabs`: frame with 20 links and 50 tabs | p95 ≤ 4 ms |
  | `tab_switch_50_tabs` | p95 ≤ 4 ms, no frame over 8 ms |
  | `idle_repaints`: 10 s idle | 0 immediate repaints; the only wake-up is the health poll, one per connection per 60 s |
  | 1 000 profiles in the tree; 50 links | frame p95 ≤ 1 ms each: cost follows what is on screen, not what is saved |
  | `grid_forms_1m`: non-default format, 1 000 000 rows scrolled | frame p95 ≤ 4 ms, no frame over 16 ms; the app's own growth < 8 MiB (second pass, after the result set's pages are touched) |
  | open state | ≤ 20 MiB for 50 tabs and 20 fake links; ≤ 40 MiB for 20 real connections |
  | threads | one per open link plus at most 2 process helpers; a link's threads end within 2 s of closing it |
  | startup, 1 000 profiles and 100 000 history rows | first frame ≤ 100 ms |

- Memory after close: the app holds nothing (App dropped, link threads ended, no cache keeps a result set).
  RSS returning to its start value is not a criterion: the macOS allocator keeps freed pages.

## Deferred scope (no card touches this)

Query timeouts, Windows/Kerberos auth, SQL formatter (the AI formats), comparing results, HTTP AI providers,
AI tool loop, sync between machines, editing data, Extended Events sessions, live query statistics, ER diagrams, AI/Explain/completion for Redis and Elasticsearch, Redis pub/sub and cluster mode,
Elasticsearch writes through the UI, scroll / PIT paging, async search, OpenSearch-specific APIs, code signing
and notarisation of release builds, auto-update.
