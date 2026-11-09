//! The application window: the panes, the session state, and the DB thread behind them.

use eframe::CreationContext;

use crate::db::protocol::{Command, Event};
use crate::db::worker::{self, WorkerHandle};
use crate::ui::connect::ConnectForm;
use crate::ui::editor::Editor;
use crate::ui::grid::{column_widths, show_grid};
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
    form: ConnectForm,
    editor: Editor,
    selected_set: usize,
    widths: Vec<Vec<f32>>,
}

impl App {
    /// Starts the DB thread, which asks the window for a repaint whenever it sends an event.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        Self::with_worker(worker::spawn(move || ctx.request_repaint()))
    }

    /// The app around an already running `worker`.
    fn with_worker(worker: WorkerHandle) -> Self {
        Self {
            worker,
            session: Session::default(),
            form: ConnectForm::new(),
            editor: Editor::new(),
            selected_set: 0,
            widths: Vec::new(),
        }
    }

    /// Hands every event that arrived since the last frame to the session and to the form,
    /// waiting for none of them.
    fn drain_events(&mut self) {
        while let Ok(event) = self.worker.events.try_recv() {
            match &event {
                Event::ConnectFailed { message } => self.form.error = Some(message.clone()),
                Event::Connected { .. } | Event::Disconnected => self.form.error = None,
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
        let query_id = self.session.start_query();
        self.selected_set = 0;
        self.widths.clear();
        self.send(Command::Execute { query_id, sql });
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

    /// The top bar: the server line and a way to close the connection, or the reason there is none.
    fn show_connection(&mut self, ui: &mut egui::Ui) {
        let mut disconnect = false;
        match self.session.server.as_deref() {
            Some(server) => {
                ui.label(server);
                disconnect = ui.button("Disconnect").clicked();
            }
            None => {
                ui.label("Not connected");
            }
        }
        if disconnect {
            self.send(Command::Disconnect);
        }
    }

    /// The form of a connection that is not open yet, and the attempt it asks for.
    fn show_connect_window(&mut self, ui: &mut egui::Ui) {
        let mut connect_to = None;
        egui::Window::new("Connect")
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| connect_to = self.form.show(ui));
        if let Some(cfg) = connect_to {
            self.send(Command::Connect(cfg));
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

    /// The status line, in red when the query failed.
    fn show_status(&self, ui: &mut egui::Ui) {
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
            self.show_connect_window(ui);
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
    use crate::model::result::{ColumnMeta, ResultSet};

    /// How wide a character is taken to be while sampling; the grid only has to agree with itself.
    const CHAR_WIDTH: f32 = 8.0;

    /// An app on channels the test holds instead of a DB thread: its sent commands and its event sender.
    fn app_on_test_channels() -> (App, Receiver<Command>, Sender<Event>) {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let app = App::with_worker(WorkerHandle {
            commands,
            events: received,
        });
        (app, sent, events)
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

    // the form is the only place a connect failure is shown, and it must not keep one after a
    // later Disconnect reopens it.
    #[test]
    fn a_connect_failure_shows_in_the_form_and_a_connect_clears_it() {
        let (mut app, _sent, events) = app_on_test_channels();

        events
            .send(Event::ConnectFailed {
                message: "tcp connect failed".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert_eq!(app.form.error.as_deref(), Some("tcp connect failed"));

        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert_eq!(app.form.error, None);
        assert_eq!(
            app.session.server.as_deref(),
            Some("Microsoft SQL Server 2022")
        );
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
}
