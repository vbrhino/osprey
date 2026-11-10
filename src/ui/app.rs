//! The application window: the panes, the session state, and the DB thread behind them.

use std::time::{SystemTime, UNIX_EPOCH};

use eframe::CreationContext;
use egui::RichText;

use crate::db::protocol::{Command, Event};
use crate::db::worker::{self, WorkerHandle};
use crate::store::db::Store;
use crate::store::profiles::Profile;
use crate::store::secrets;
use crate::ui::editor::Editor;
use crate::ui::grid::{column_widths, show_grid};
use crate::ui::profiles::{ProfileAction, ProfileManager, environment_color};
use crate::ui::session::{Session, Status};

/// Rows of a result set sampled once for its column widths.
const SAMPLE_ROWS: usize = 200;

/// The narrowest width `column_widths` accepts for a sampled column.
const MIN_SAMPLED_WIDTH: f32 = 40.0;

/// The widest width `column_widths` accepts for a sampled column.
const MAX_SAMPLED_WIDTH: f32 = 400.0;

/// The window: connection bar, SQL editor, result sets and status line, fed by the DB thread.
pub struct App {
    worker: WorkerHandle,
    session: Session,
    /// Profiles, history and favorite tables; None when not even an in-memory store opened.
    store: Option<Store>,
    /// Why the store is not the file on disk, shown in red in the status line.
    store_error: Option<String>,
    /// The saved connections, listed while no connection is open.
    profiles: ProfileManager,
    /// The profile the open connection was made from, kept without its password.
    connected: Option<Profile>,
    editor: Editor,
    selected_set: usize,
    widths: Vec<Vec<f32>>,
}

impl App {
    /// Starts the DB thread, which asks the window for a repaint whenever it sends an event, and
    /// opens the store the profiles and history live in.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let (store, store_error) = open_store();
        Self::with_worker(
            worker::spawn(move || ctx.request_repaint()),
            store,
            store_error,
        )
    }

    /// The app around an already running `worker`, on `store` and the reason it is not the file.
    fn with_worker(
        worker: WorkerHandle,
        store: Option<Store>,
        store_error: Option<String>,
    ) -> Self {
        let mut app = Self {
            worker,
            session: Session::default(),
            store,
            store_error,
            profiles: ProfileManager::new(Vec::new()),
            connected: None,
            editor: Editor::new(),
            selected_set: 0,
            widths: Vec::new(),
        };
        app.reload_profiles();
        app
    }

    /// Hands every event that arrived since the last frame to the session and to the connection
    /// manager, waiting for none of them.
    fn drain_events(&mut self) {
        while let Ok(event) = self.worker.events.try_recv() {
            match &event {
                Event::ConnectFailed { message } => {
                    self.connected = None;
                    self.profiles.set_error(Some(message.clone()));
                }
                Event::Connected { .. } => self.profiles.set_error(None),
                Event::Disconnected => {
                    self.connected = None;
                    self.profiles.set_error(None);
                }
                _ => {}
            }
            self.session.apply(event);
        }
    }

    /// Starts `sql` as a query; a query already running, or no connection to run it on, ignores it.
    fn run(&mut self, sql: String) {
        if self.session.server.is_none() || self.session.is_running() {
            return;
        }
        self.record(&sql);
        let query_id = self.session.start_query();
        self.selected_set = 0;
        self.widths.clear();
        self.send(Command::Execute { query_id, sql });
    }

    /// Files `sql` under the database it runs in; a query with no database yet is not recorded.
    fn record(&mut self, sql: &str) {
        let (Some(key), Some(store)) = (self.session.context.clone(), self.store.as_ref()) else {
            return;
        };
        if let Err(error) = store.record_query(&key, sql, now_ms()) {
            self.store_error = Some(format!("history is not saved: {error}"));
        }
    }

    /// Carries out what the connection manager asked for, against the store and the keychain.
    fn apply_action(&mut self, action: ProfileAction) {
        match action {
            ProfileAction::Connect(profile) => self.connect(profile),
            ProfileAction::Save { profile, password } => self.save(profile, password),
            ProfileAction::Delete(id) => self.delete(id),
        }
    }

    /// Opens the connection a profile describes; its password comes from its keychain entry.
    fn connect(&mut self, profile: Profile) {
        let password = match profile.id {
            Some(id) => match secrets::password(id) {
                Ok(password) => password.unwrap_or_default(),
                Err(error) => {
                    self.profiles.set_error(Some(error.to_string()));
                    return;
                }
            },
            // A profile that was never saved has no id, so no keychain entry to read.
            None => String::new(),
        };
        self.profiles.set_error(None);

        let mut connected = profile.clone();
        connected.cfg.password.clear();
        self.connected = Some(connected);

        let mut cfg = profile.cfg;
        cfg.password = password;
        self.send(Command::Connect(cfg));
    }

    /// Writes the profile, then its password when the form typed one, and shows the list again.
    fn save(&mut self, profile: Profile, password: Option<String>) {
        let Some(store) = self.store.as_ref() else {
            self.profiles.set_error(self.store_error.clone());
            return;
        };
        let id = match store.save_profile(&profile) {
            Ok(id) => id,
            Err(error) => {
                self.profiles.set_error(Some(error.to_string()));
                return;
            }
        };
        let keychain = password
            .as_deref()
            .and_then(|password| secrets::set_password(id, password).err())
            .map(|error| error.to_string());
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profiles.set_error(Some(message));
        }
    }

    /// Removes the profile and its keychain entry, and shows the list again.
    fn delete(&mut self, id: i64) {
        let Some(store) = self.store.as_ref() else {
            self.profiles.set_error(self.store_error.clone());
            return;
        };
        if let Err(error) = store.delete_profile(id) {
            self.profiles.set_error(Some(error.to_string()));
            return;
        }
        self.reload_profiles();
        if let Err(error) = secrets::delete_password(id) {
            self.profiles.set_error(Some(error.to_string()));
        }
    }

    /// Reads the saved profiles back into the manager; a store that cannot be read says so there.
    fn reload_profiles(&mut self) {
        match self.store.as_ref().map(Store::profiles) {
            Some(Ok(profiles)) => self.profiles.set_profiles(profiles),
            Some(Err(error)) => self.profiles.set_error(Some(error.to_string())),
            None => {}
        }
    }

    /// Sends `command` to the DB thread; a closed channel means that thread stopped.
    fn send(&mut self, command: Command) {
        if self.worker.commands.send(command).is_err() {
            self.session.status = Status::Failed("the database thread stopped".to_owned());
        }
    }

    /// Samples the widths of set `index` on the first frame it has rows and keeps them after that;
    /// a set without rows has nothing to sample and stays without widths.
    fn ensure_widths(&mut self, index: usize, char_width: f32) {
        self.widths.resize(self.session.sets.len(), Vec::new());
        if self.session.sets[index].row_count() == 0 || !self.widths[index].is_empty() {
            return;
        }
        self.widths[index] = column_widths(
            &self.session.sets[index],
            SAMPLE_ROWS,
            char_width,
            MIN_SAMPLED_WIDTH,
            MAX_SAMPLED_WIDTH,
        );
    }

    /// The bar of an open connection: the profile it was made from in that environment's colour,
    /// the server line, and the way to close it.
    fn show_connection(&mut self, ui: &mut egui::Ui) {
        let Some(server) = self.session.server.clone() else {
            ui.label("Not connected");
            return;
        };
        let connected = self.connected.clone();
        let color = connected
            .as_ref()
            .map_or(ui.visuals().panel_fill, |profile| {
                environment_color(profile.environment)
            });
        let text = bar_text(color);
        let mut disconnect = false;

        egui::Frame::new()
            .fill(color)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(profile) = &connected {
                        ui.label(RichText::new(profile_label(profile)).color(text).strong());
                        if profile.cfg.read_only {
                            ui.label(RichText::new("READ ONLY").color(text).strong());
                        }
                    }
                    ui.label(RichText::new(server).color(text));
                    disconnect = ui.button("Disconnect").clicked();
                });
            });

        if disconnect {
            self.send(Command::Disconnect);
        }
    }

    /// The saved connections, and the attempt one of them asks for; the only way in while no
    /// connection is open.
    fn show_connections(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        egui::Window::new("Connections")
            .collapsible(false)
            .show(ui.ctx(), |ui| action = self.profiles.show(ui));
        if let Some(action) = action {
            self.apply_action(action);
        }
    }

    /// The result sets of the latest query: a tab per set, and the grid of the selected one.
    fn show_results(&mut self, ui: &mut egui::Ui) {
        if self.session.sets.is_empty() {
            return;
        }

        ui.horizontal_wrapped(|ui| {
            for (index, set) in self.session.sets.iter().enumerate() {
                let label = format!("Result {} ({} rows)", index + 1, set.row_count());
                if ui
                    .selectable_label(index == self.selected_set, label)
                    .clicked()
                {
                    self.selected_set = index;
                }
            }
        });
        ui.separator();

        let index = self.selected_set;
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let char_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font_id, '0'));
        self.ensure_widths(index, char_width);

        let set = &self.session.sets[index];
        if self.widths[index].is_empty() {
            let flat = vec![MIN_SAMPLED_WIDTH; set.columns().len()];
            show_grid(ui, set, &flat);
        } else {
            show_grid(ui, set, &self.widths[index]);
        }
    }

    /// The status line: why nothing is saved, and what the latest query did, both in red when
    /// they failed.
    fn show_status(&self, ui: &mut egui::Ui) {
        if let Some(error) = &self.store_error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        let failed = matches!(self.session.status, Status::Failed(_));
        match status_text(&self.session.status) {
            Some(text) if failed => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, text);
            }
            Some(text) => {
                ui.label(text);
            }
            None => {}
        }
    }
}

/// The store profiles and history are kept in, and why it is not the file on disk.
///
/// An in-memory store keeps the app usable when the data directory cannot be written. A store that
/// cannot be opened at all leaves the app with nothing to save to, which is what the message says.
fn open_store() -> (Option<Store>, Option<String>) {
    match Store::open_default() {
        Ok(store) => (Some(store), None),
        Err(error) => (
            Store::open_in_memory().ok(),
            Some(format!("history and profiles are not saved: {error}")),
        ),
    }
}

/// Milliseconds since the unix epoch, the clock the history timestamps run on.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

/// The text colour that stays readable on a bar filled with `color`.
fn bar_text(color: egui::Color32) -> egui::Color32 {
    if color.intensity() > 0.5 {
        egui::Color32::BLACK
    } else {
        egui::Color32::WHITE
    }
}

/// How the bar names the connected profile: its folder, its name, its environment.
fn profile_label(profile: &Profile) -> String {
    if profile.folder.is_empty() {
        format!("{} · {}", profile.name, profile.environment.label())
    } else {
        format!(
            "{} / {} · {}",
            profile.folder,
            profile.name,
            profile.environment.label()
        )
    }
}

/// What the status line says about `status`: nothing while no query has run yet.
fn status_text(status: &Status) -> Option<String> {
    match status {
        Status::Idle => None,
        Status::Running { rows } => Some(format!("{rows} rows…")),
        Status::Done { rows, elapsed } => {
            let secs = elapsed.as_secs_f64();
            Some(format!("{rows} rows in {secs:.2} s"))
        }
        Status::Failed(message) => Some(message.clone()),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();

        egui::Panel::top("connection").show(ui, |ui| self.show_connection(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.show_status(ui));
        let run = egui::Panel::top("editor")
            .resizable(true)
            .show(ui, |ui| self.editor.show(ui));
        egui::CentralPanel::default().show(ui, |ui| self.show_results(ui));

        if let Some(sql) = run.inner {
            self.run(sql);
        }
        if self.session.server.is_none() {
            self.show_connections(ui);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.worker.commands.send(Command::Shutdown);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::time::{Duration, Instant};

    use super::*;
    use crate::conn::config::{ConnConfig, DbKey};
    use crate::model::result::{ColumnMeta, ResultSet};
    use crate::store::profiles::Environment;

    /// How wide a character is taken to be while sampling; the grid only has to agree with itself.
    const CHAR_WIDTH: f32 = 8.0;

    /// An app on channels the test holds instead of a DB thread: its sent commands and its event sender.
    fn app_on_test_channels() -> (App, Receiver<Command>, Sender<Event>) {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let app = App::with_worker(
            WorkerHandle {
                commands,
                events: received,
            },
            Some(Store::open_in_memory().expect("in memory store")),
            None,
        );
        (app, sent, events)
    }

    /// The store the test app writes to.
    fn store(app: &App) -> &Store {
        app.store.as_ref().expect("the test store")
    }

    /// A saved profile as the store hands it back: no password, `read_only` as given.
    fn profile(
        id: Option<i64>,
        folder: &str,
        name: &str,
        env: Environment,
        read_only: bool,
    ) -> Profile {
        Profile {
            id,
            folder: folder.to_owned(),
            name: name.to_owned(),
            environment: env,
            cfg: ConnConfig {
                host: "example.test".to_owned(),
                port: 1433,
                database: None,
                user: "sa".to_owned(),
                password: String::new(),
                trust_cert: true,
                encrypt: true,
                read_only,
            },
        }
    }

    /// `count` columns named `c0..`, of the type the grid does not care about.
    fn columns(count: usize) -> Vec<ColumnMeta> {
        (0..count)
            .map(|index| ColumnMeta {
                name: format!("c{index}"),
                type_name: "int".to_owned(),
            })
            .collect()
    }

    /// A chunk of `rows` rows of `count` columns, every cell holding `value`.
    fn chunk(count: usize, rows: usize, value: &str) -> ResultSet {
        let mut set = ResultSet::new(columns(count));
        for _ in 0..rows * count {
            set.push_cell(|text| {
                text.push_str(value);
                true
            })
            .unwrap();
        }
        set
    }

    /// Connects `app` and starts one query on it, returning the id the worker reports under.
    fn connected_query(app: &mut App, sql: &str) -> u64 {
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.run(sql.to_owned());
        app.session.query_id
    }

    /// The text `pane` draws for the user: the second of two frames, because a window lays out
    /// its contents on the frame after the one that opened it.
    fn drawn(mut pane: impl FnMut(&mut egui::Ui)) -> Vec<String> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        ctx.run_ui(input.clone(), &mut pane)
            .drop_without_applying_deltas();
        let output = ctx.run_ui(input, pane);
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        texts
    }

    /// The text of the connection bar of `app`.
    fn bar_texts(app: &mut App) -> Vec<String> {
        drawn(|ui| app.show_connection(ui))
    }

    /// The text of the connections window of `app`.
    fn connection_texts(app: &mut App) -> Vec<String> {
        drawn(|ui| app.show_connections(ui))
    }

    // a run request while a query runs, or with nothing to run it on, would leave the worker
    // streaming two queries at once, or fail on the server instead of in the UI; the tabs of the
    // replaced query would then index a set the new one never has.
    #[test]
    fn a_query_starts_only_when_connected_and_idle() {
        let (mut app, sent, _events) = app_on_test_channels();

        app.run("SELECT 1".to_owned());
        assert!(sent.try_recv().is_err(), "not connected: nothing to run on");
        assert_eq!(app.session.status, Status::Idle);

        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.selected_set = 2;
        app.run("SELECT 1".to_owned());
        let command = sent
            .try_recv()
            .expect("connected and idle: the query goes out");
        let Command::Execute { query_id, sql } = command else {
            panic!("a run request sends Command::Execute");
        };
        assert_eq!(query_id, 1);
        assert_eq!(sql, "SELECT 1");
        assert!(app.session.is_running());
        assert_eq!(app.selected_set, 0, "the tabs start over with the query");

        app.run("SELECT 2".to_owned());
        assert!(
            sent.try_recv().is_err(),
            "a running query is not interrupted"
        );
    }

    // a DB thread that is gone takes no command: dropping the command silently leaves the UI
    // Running forever, because run() already started the query.
    #[test]
    fn a_command_to_a_stopped_db_thread_fails_the_query() {
        let (mut app, sent, _events) = app_on_test_channels();
        drop(sent);

        connected_query(&mut app, "SELECT 1");
        assert!(matches!(app.session.status, Status::Failed(_)));
    }

    // the worker answers a whole query between two frames: draining one event per frame leaves
    // the grid, the tabs and the status line behind, or never catches up at all.
    #[test]
    fn one_drain_hands_over_every_queued_event() {
        let (mut app, _sent, events) = app_on_test_channels();
        let query_id = connected_query(&mut app, "SELECT a, b FROM t");

        events
            .send(Event::ResultStarted {
                query_id,
                set_index: 0,
                columns: columns(2),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(2, 3, "x"),
            })
            .unwrap();
        events
            .send(Event::QueryDone {
                query_id,
                elapsed: Duration::from_millis(1_500),
                total_rows: 3,
            })
            .unwrap();
        app.drain_events();

        assert_eq!(app.session.sets[0].row_count(), 3);
        assert_eq!(
            app.session.status,
            Status::Done {
                rows: 3,
                elapsed: Duration::from_millis(1_500)
            }
        );
    }

    // the cache is keyed by set index, so it belongs to the query: a new query whose first set
    // arrives before the app draws again would otherwise be drawn with the widths of the set it
    // replaced — a different column count misaligns every cell against the grid's own assert.
    #[test]
    fn a_new_query_drops_the_widths_of_the_one_it_replaces() {
        let (mut app, _sent, events) = app_on_test_channels();

        let first = connected_query(&mut app, "SELECT a, b, c FROM t");
        events
            .send(Event::ResultStarted {
                query_id: first,
                set_index: 0,
                columns: columns(3),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id: first,
                set_index: 0,
                rows: chunk(3, 5, "x"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert_eq!(app.widths[0].len(), 3);

        events
            .send(Event::QueryDone {
                query_id: first,
                elapsed: Duration::from_millis(1),
                total_rows: 5,
            })
            .unwrap();
        app.drain_events();

        let second = connected_query(&mut app, "SELECT a, b, c, d, e FROM u");
        events
            .send(Event::ResultStarted {
                query_id: second,
                set_index: 0,
                columns: columns(5),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id: second,
                set_index: 0,
                rows: chunk(5, 1, "y"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert_eq!(app.widths[0].len(), 5, "the new set is sampled on its own");
    }

    // widths are sampled once per set: resampling as more rows stream in makes the columns jump
    // under the cursor, and sampling a set without rows fixes its widths before its content is known.
    #[test]
    fn a_set_is_sampled_once_and_only_once_it_has_rows() {
        let (mut app, _sent, events) = app_on_test_channels();
        let query_id = connected_query(&mut app, "SELECT a FROM t");

        events
            .send(Event::ResultStarted {
                query_id,
                set_index: 0,
                columns: columns(1),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert!(app.widths[0].is_empty(), "no rows yet: nothing sampled");

        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(1, 4, "value"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        let sampled = app.widths[0].clone();
        assert_eq!(sampled.len(), 1);

        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(1, 9, "a much wider value than before"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert_eq!(
            app.widths[0], sampled,
            "the set keeps the widths it was sampled at"
        );
    }

    // the status line is what tells the user what a query cost: the card asks for two decimals
    // of seconds, and a running count that keeps growing.
    #[test]
    fn the_status_line_counts_rows_and_shows_two_decimal_seconds() {
        assert_eq!(status_text(&Status::Idle), None);
        assert_eq!(
            status_text(&Status::Running { rows: 7 }).as_deref(),
            Some("7 rows…")
        );
        assert_eq!(
            status_text(&Status::Done {
                rows: 10,
                elapsed: Duration::from_millis(1_500),
            })
            .as_deref(),
            Some("10 rows in 1.50 s")
        );
        assert_eq!(
            status_text(&Status::Failed("Incorrect syntax near 'SELCT'.".to_owned())).as_deref(),
            Some("Incorrect syntax near 'SELCT'.")
        );
    }

    // the DB thread ends on `Shutdown`, not by itself: without it on exit the thread, and the
    // connection it holds, outlive the window.
    #[test]
    fn on_exit_ends_the_db_thread() {
        let cc = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&cc);

        eframe::App::on_exit(&mut app, None);

        let deadline = Instant::now() + Duration::from_secs(5);
        while app.worker.commands.send(Command::Disconnect).is_ok() {
            if Instant::now() >= deadline {
                panic!("the DB thread still takes commands after on_exit");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    // a query the history never saw is gone from the panel the moment its grid is replaced: the
    // run that streams the rows has to file the sql under the database the server named.
    #[test]
    fn a_run_records_the_query_for_its_database() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.session.context = Some(DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        });

        app.run("SELECT 1".to_owned());

        let key = app
            .session
            .context
            .as_ref()
            .expect("the context of the run");
        let entries = store(&app).history(key, "", 10).expect("history");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].sql, "SELECT 1");
    }

    // a query run before the worker reported which database it is in has no database to belong
    // to: recording it anyway files it under a name no other query of that server shares.
    #[test]
    fn a_run_without_a_context_records_nothing() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());

        app.run("SELECT 1".to_owned());

        let rows: i64 = store(&app)
            .conn()
            .query_row("SELECT count(*) FROM history", [], |row| row.get(0))
            .expect("history count");
        assert_eq!(rows, 0);
    }

    // the profile's read_only is what gates every query, and the app must not hold the password
    // of a connection it did not make: the worker gets the configuration, the bar gets the profile.
    #[test]
    fn connecting_a_profile_sends_its_configuration_and_keeps_no_password() {
        let (mut app, sent, _events) = app_on_test_channels();
        // id None: the profile was never saved, so there is no keychain entry to read and the
        // connection opens with an empty password.
        let typed = profile(None, "clients", "acerta", Environment::Acceptance, true);
        let typed = Profile {
            cfg: ConnConfig {
                password: "secret".to_owned(),
                ..typed.cfg
            },
            ..typed
        };

        app.apply_action(ProfileAction::Connect(typed.clone()));

        let Command::Connect(cfg) = sent.try_recv().expect("Connect sends Command::Connect") else {
            panic!("the manager's Connect asks the worker to connect");
        };
        assert_eq!(
            cfg,
            ConnConfig {
                password: String::new(),
                ..typed.cfg.clone()
            },
            "host, port, database, user and read_only go to the worker as the profile has them"
        );

        let mut kept = typed.clone();
        kept.cfg.password.clear();
        assert_eq!(
            app.connected,
            Some(kept),
            "the connected profile keeps no password"
        );
    }

    // the manager is the only place a connect failure is shown while no connection is open: an
    // app that drops the event leaves the user staring at the profile list.
    #[test]
    fn a_connect_failure_shows_in_the_manager_and_a_connect_clears_it() {
        let (mut app, _sent, events) = app_on_test_channels();

        events
            .send(Event::ConnectFailed {
                message: "tcp connect failed".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert!(
            connection_texts(&mut app)
                .iter()
                .any(|text| text == "tcp connect failed"),
            "the failure is shown where the connection was asked for"
        );

        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert!(
            !connection_texts(&mut app)
                .iter()
                .any(|text| text == "tcp connect failed"),
            "an open connection retires the failure of the attempt before it"
        );
    }

    // the bar is the warning a live server carries: without the profile line the user cannot see
    // which environment they are on, nor that the connection cannot write.
    #[test]
    fn the_bar_names_the_connected_profile_and_its_read_only_state() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.connected = Some(profile(
            Some(1),
            "clients",
            "acerta",
            Environment::Acceptance,
            true,
        ));

        let texts = bar_texts(&mut app);
        assert!(
            texts.iter().any(|text| text == "clients / acerta · acc"),
            "{texts:?}"
        );
        assert!(texts.iter().any(|text| text == "READ ONLY"), "{texts:?}");
    }

    // a Save that writes no row leaves the connection the user just filled in gone with the frame
    // that closed the form.
    #[test]
    fn saving_a_profile_writes_its_row_to_the_store() {
        let (mut app, _sent, _events) = app_on_test_channels();

        app.apply_action(ProfileAction::Save {
            profile: profile(None, "clients", "acerta", Environment::Test, true),
            password: None,
        });

        let saved = store(&app).profiles().expect("profiles");
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "acerta");
        assert_eq!(saved[0].folder, "clients");
        assert!(saved[0].id.is_some(), "the store names the new profile");
    }

    // a Delete that leaves the row behind keeps offering a connection to a profile the user removed.
    #[test]
    fn deleting_a_profile_removes_its_row_from_the_store() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.apply_action(ProfileAction::Save {
            profile: profile(None, "", "acerta", Environment::Test, true),
            password: None,
        });
        let id = store(&app).profiles().expect("profiles")[0]
            .id
            .expect("the id the save got");

        app.apply_action(ProfileAction::Delete(id));

        assert!(store(&app).profiles().expect("profiles").is_empty());
    }
}
