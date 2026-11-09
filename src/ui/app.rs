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

/// The narrowest column the grid accepts from the sample.
const MIN_COLUMN_WIDTH: f32 = 40.0;

/// The widest column the grid accepts from the sample.
const MAX_COLUMN_WIDTH: f32 = 400.0;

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
        Self {
            worker: worker::spawn(move || ctx.request_repaint()),
            session: Session::default(),
            form: ConnectForm::new(),
            editor: Editor::new(),
            selected_set: 0,
            widths: Vec::new(),
        }
    }

    /// Hands every event that arrived since the last frame to the session, waiting for none of them.
    fn drain_events(&mut self) {
        while let Ok(event) = self.worker.events.try_recv() {
            if let Event::ConnectFailed { message } = &event {
                self.form.error = Some(message.clone());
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
        self.send(Command::Execute { query_id, sql });
    }

    /// Sends `command` to the DB thread; a closed channel means that thread stopped.
    fn send(&mut self, command: Command) {
        if self.worker.commands.send(command).is_err() {
            self.session.status = Status::Failed("the database thread stopped".to_owned());
        }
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
        self.widths.resize(self.session.sets.len(), Vec::new());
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
        if self.widths[index].is_empty() && self.session.sets[index].row_count() > 0 {
            let font_id = egui::TextStyle::Body.resolve(ui.style());
            let char_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font_id, '0'));
            let computed = column_widths(
                &self.session.sets[index],
                SAMPLE_ROWS,
                char_width,
                MIN_COLUMN_WIDTH,
                MAX_COLUMN_WIDTH,
            );
            self.widths[index] = computed;
        }
        show_grid(ui, &self.session.sets[index], &self.widths[index]);
    }

    /// The status line: how far the running query got, what the last one cost, or why it failed.
    fn show_status(&self, ui: &mut egui::Ui) {
        match &self.session.status {
            Status::Idle => {}
            Status::Running { rows } => {
                ui.label(format!("{rows} rows…"));
            }
            Status::Done { rows, elapsed } => {
                ui.label(format!("{} rows in {:.2} s", rows, elapsed.as_secs_f64()));
            }
            Status::Failed(message) => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, message);
            }
        }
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
    use std::sync::mpsc::{self, Receiver};
    use std::time::{Duration, Instant};

    use super::*;

    /// An app whose worker channels the test holds, instead of a DB thread.
    fn app_on_test_channels() -> (App, Receiver<Command>) {
        let (commands, sent) = mpsc::channel();
        let (_events, received) = mpsc::channel();
        let app = App {
            worker: WorkerHandle {
                commands,
                events: received,
            },
            session: Session::default(),
            form: ConnectForm::new(),
            editor: Editor::new(),
            selected_set: 0,
            widths: Vec::new(),
        };
        (app, sent)
    }

    // a run request while a query runs, or with nothing to run it on, would leave the worker
    // streaming two queries at once, or fail the query on the server instead of in the UI.
    #[test]
    fn a_query_starts_only_when_connected_and_idle() {
        let (mut app, sent) = app_on_test_channels();

        app.run("SELECT 1".to_owned());
        assert!(sent.try_recv().is_err(), "not connected: nothing to run on");

        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.run("SELECT 1".to_owned());
        let command = sent
            .try_recv()
            .expect("connected and idle: the query goes out");
        let Command::Execute { query_id, sql } = command else {
            panic!("a run request sends Command::Execute");
        };
        assert_eq!(query_id, 1);
        assert_eq!(sql, "SELECT 1");

        app.run("SELECT 2".to_owned());
        assert!(
            sent.try_recv().is_err(),
            "a running query is not interrupted"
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
