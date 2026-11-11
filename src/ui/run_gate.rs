//! The decision in front of every run, and the dialog it can open.

use crate::kv::command::parse_line;
use crate::kv::readonly::check_read_only as check_kv_line;
use crate::sql::readonly::{Refused, check_read_only};

/// Reason of an override on a script the gate lets through anyway.
const NO_WRITE: &str = "no write detected";

/// Lines of the script the dialog shows before it cuts the rest off.
const SHOWN_LINES: usize = 10;

/// Question of the single-use override on a read-only connection.
const OVERRIDE_TITLE: &str = "Run with writes allowed?";

/// Question of a run confirmed because the database asks for it.
const WRITE_TITLE: &str = "This script writes";

/// Button that lets the run go ahead.
const CONFIRM: &str = "Confirm";

/// Button that stops the run.
const CANCEL: &str = "Cancel";

/// Names the modal so its state survives across frames.
const MODAL: &str = "run_gate_confirm";

/// Width of the dialog, so a wide script wraps inside it instead of off screen.
const WIDTH: f32 = 460.0;

/// What a run request does: send the script, or ask the user first.
#[derive(Clone, Debug, PartialEq)]
pub enum Gate {
    /// Send the script to the worker.
    Run {
        /// Skip the read-only gate and its backstop for this one command.
        allow_write: bool,
    },
    /// Ask the user first; the dialog shows `reason`.
    Confirm {
        /// Which question the dialog asks.
        kind: ConfirmKind,
        /// Why the run needs asking, in the gate's own words.
        reason: String,
    },
}

/// Which of the two confirmations a run needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmKind {
    /// Writes on a read-only connection, allowed for this run only.
    Override,
    /// A write on a database that asks to be confirmed.
    Write,
}

/// What a run request does: `read_only` and `override_on` of the connection, `confirm_writes` of the database.
pub fn decide(sql: &str, read_only: bool, override_on: bool, confirm_writes: bool) -> Gate {
    if read_only {
        if override_on {
            return Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: gate_reason(sql),
            };
        }
        return Gate::Run { allow_write: false };
    }
    if confirm_writes && let Err(refused) = check_read_only(sql) {
        return Gate::Confirm {
            kind: ConfirmKind::Write,
            reason: refused.0,
        };
    }
    Gate::Run { allow_write: false }
}

/// What the gate has against `sql`, or that it has nothing.
fn gate_reason(sql: &str) -> String {
    match check_read_only(sql) {
        Ok(()) => NO_WRITE.to_owned(),
        Err(refused) => refused.0,
    }
}

/// What a Redis run request does: `read_only` and `override_on` of the connection, `confirm_writes`
/// of the database, with every line of `script` classified by the Redis gate.
pub fn decide_kv(script: &str, read_only: bool, override_on: bool, confirm_writes: bool) -> Gate {
    if read_only {
        if override_on {
            return Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: kv_reason(script),
            };
        }
        return Gate::Run { allow_write: false };
    }
    if confirm_writes && let Err(refused) = check_kv_script(script) {
        return Gate::Confirm {
            kind: ConfirmKind::Write,
            reason: refused.0,
        };
    }
    Gate::Run { allow_write: false }
}

/// What the Redis gate has against `script`, or that it has nothing.
fn kv_reason(script: &str) -> String {
    match check_kv_script(script) {
        Ok(()) => NO_WRITE.to_owned(),
        Err(refused) => refused.0,
    }
}

/// Ok when every non-empty line of `script` only reads; a line that is not a command counts as a
/// write, because the Redis gate has no backstop to fall back on.
fn check_kv_script(script: &str) -> Result<(), Refused> {
    for line in script.lines().map(str::trim) {
        if line.is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(args) => check_kv_line(&args)?,
            Err(message) => return Err(Refused(message)),
        }
    }
    Ok(())
}

/// The question a `ConfirmKind` asks, as the title of its dialog.
fn title(kind: ConfirmKind) -> &'static str {
    match kind {
        ConfirmKind::Override => OVERRIDE_TITLE,
        ConfirmKind::Write => WRITE_TITLE,
    }
}

/// The first `count` lines of `sql`, with `…` standing for the lines left out.
fn shown_lines(sql: &str, count: usize) -> String {
    let mut rest = sql.lines();
    let mut text = rest.by_ref().take(count).collect::<Vec<_>>().join("\n");
    if rest.next().is_some() {
        text.push('\n');
        text.push('…');
    }
    text
}

/// The dialog a `Gate::Confirm` opens: which database, what it does, and what runs.
pub struct ConfirmDialog {
    sql: String,
    database: String,
    kind: ConfirmKind,
    reason: String,
}

impl ConfirmDialog {
    /// The dialog for one run that needs asking.
    pub fn new(sql: String, database: String, kind: ConfirmKind, reason: String) -> Self {
        Self {
            sql,
            database,
            kind,
            reason,
        }
    }

    /// Draws the modal: `Some(true)` runs, `Some(false)` cancels, `None` asks again next frame.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<bool> {
        let modal = egui::Modal::new(egui::Id::unique(MODAL)).show(ctx, |ui| self.draw(ui));
        match modal.inner {
            Some(answer) => Some(answer),
            None if modal.should_close() => Some(false),
            None => None,
        }
    }

    /// The script the user is being asked about.
    pub fn sql(&self) -> &str {
        &self.sql
    }

    /// Which question the dialog asks.
    pub fn kind(&self) -> ConfirmKind {
        self.kind
    }

    /// The content of the modal: the question, its grounds, the script, and the two answers.
    fn draw(&self, ui: &mut egui::Ui) -> Option<bool> {
        ui.set_width(WIDTH);
        ui.heading(title(self.kind));
        ui.label(format!("Database: {}", self.database));
        ui.label(&self.reason);
        ui.separator();
        ui.label(
            egui::RichText::new(shown_lines(&self.sql, SHOWN_LINES))
                .monospace()
                .small(),
        );
        ui.add_space(8.0);
        let mut answer = None;
        ui.horizontal(|ui| {
            if ui.button(CONFIRM).clicked() {
                answer = Some(true);
            }
            if ui.button(CANCEL).clicked() {
                answer = Some(false);
            }
        });
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A read-only connection needs no asking: the worker refuses the write itself. Run it with
    // allow_write off, or the override of an earlier run still applies.
    #[test]
    fn read_only_without_override_runs_without_write() {
        assert_eq!(
            decide("INSERT INTO t VALUES (1)", true, false, false),
            Gate::Run { allow_write: false }
        );
    }

    // confirm_writes is a setting of a database that allows writes; on a read-only connection it
    // must not open a dialog the user never asked for.
    #[test]
    fn read_only_ignores_the_confirm_writes_setting() {
        assert_eq!(
            decide("INSERT INTO t VALUES (1)", true, false, true),
            Gate::Run { allow_write: false }
        );
    }

    // The override is the one place a run may write, so it is the one that asks; the reason is the
    // gate's own words, which is what tells the user which statement they are approving.
    #[test]
    fn override_asks_with_the_gates_reason() {
        assert_eq!(
            decide("INSERT INTO t VALUES (1)", true, true, false),
            Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: "INSERT is not allowed".to_owned()
            }
        );
    }

    // An override on a script that only reads still asks, because the run skips the backstop
    // transaction too; saying "no write detected" is what keeps that honest instead of silent.
    #[test]
    fn override_on_a_read_only_script_says_no_write_was_found() {
        assert_eq!(
            decide("SELECT 1", true, true, false),
            Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: NO_WRITE.to_owned()
            }
        );
    }

    // Confirm-before-write is decided by the gate itself: a script it refuses writes, and the
    // reason has to name the statement, not the read-only prefix of another connection.
    #[test]
    fn confirm_writes_asks_for_a_script_the_gate_refuses() {
        assert_eq!(
            decide("DELETE FROM t", false, false, true),
            Gate::Confirm {
                kind: ConfirmKind::Write,
                reason: "DELETE is not allowed".to_owned()
            }
        );
    }

    // A script the gate accepts needs no confirmation on a writable database; asking for every run
    // there would train the user to press Confirm without reading.
    #[test]
    fn confirm_writes_leaves_a_read_only_script_alone() {
        assert_eq!(
            decide("SELECT 1", false, false, true),
            Gate::Run { allow_write: false }
        );
    }

    // The setting is per database and unset means off: without that, every run on a production
    // database would open a dialog.
    #[test]
    fn no_confirmation_without_the_setting() {
        assert_eq!(
            decide("UPDATE t SET a = 1", false, false, false),
            Gate::Run { allow_write: false }
        );
    }

    // Redis has no backstop transaction: on a read-only connection the worker refuses the write
    // itself, so the run goes out without asking and without an override.
    #[test]
    fn kv_read_only_runs_without_asking() {
        assert_eq!(
            decide_kv("SET a 1", true, false, false),
            Gate::Run { allow_write: false }
        );
    }

    // The override question has to name the Redis command the user is approving, in the Redis
    // gate's own words, not the SQL gate's words for another script.
    #[test]
    fn kv_override_asks_with_the_redis_reason() {
        assert_eq!(
            decide_kv("GET a\nSET a 1", true, true, false),
            Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: "SET can change data or block the server".to_owned()
            }
        );
    }

    // Confirm-before-write on a Redis connection is decided line by line: a script of reads needs
    // no asking, a script with one write does.
    #[test]
    fn kv_confirm_writes_asks_only_for_a_script_that_writes() {
        assert_eq!(
            decide_kv("GET a", false, false, true),
            Gate::Run { allow_write: false }
        );
        assert_eq!(
            decide_kv("DEL a", false, false, true),
            Gate::Confirm {
                kind: ConfirmKind::Write,
                reason: "DEL can change data or block the server".to_owned()
            }
        );
    }

    // A line the Redis command parser cannot read is a line whose effect nobody knows, so it
    // counts as a write; treating it as a read would let `SET a` hide behind an unbalanced quote.
    #[test]
    fn kv_an_unparsable_line_counts_as_a_write() {
        assert_eq!(
            decide_kv("GET \"unclosed", false, false, true),
            Gate::Confirm {
                kind: ConfirmKind::Write,
                reason: crate::kv::command::parse_line("GET \"unclosed").unwrap_err()
            }
        );
    }

    // A dialog that answers on the frame it opens never shows its question; a modal keeps asking
    // until the user says something.
    #[test]
    fn dialog_stays_open_until_answered() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        let (answer, _) = frame(&ctx, &mut dialog, &[]);
        assert_eq!(answer, None);
    }

    // Esc is how a user backs out of a dialog without reaching for the mouse; if the modal does not
    // consume it, the dialog hangs open over the editor.
    #[test]
    fn esc_cancels_the_dialog() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        frame(&ctx, &mut dialog, &[]);
        let esc = [egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }];
        let (answer, _) = frame(&ctx, &mut dialog, &esc);
        assert_eq!(answer, Some(false));
    }

    // Confirm is the answer that lets a write through; if it is wired to the wrong button, the
    // user's yes is read as a no.
    #[test]
    fn confirm_button_answers_yes() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        assert_eq!(click(&ctx, &mut dialog, CONFIRM), Some(true));
    }

    // Cancel is the only answer that stops a write; if it is wired to `Some(true)`, or dropped, the
    // user's no runs the script anyway.
    #[test]
    fn cancel_button_answers_no() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        assert_eq!(click(&ctx, &mut dialog, CANCEL), Some(false));
    }

    // The two questions are not the same: one lets a write through a read-only connection for this
    // run only, the other confirms a write the database allows. A shared or swapped heading tells the
    // user the wrong thing about what Confirm would do.
    #[test]
    fn dialog_names_its_question_for_its_kind() {
        for (kind, heading) in [
            (ConfirmKind::Override, OVERRIDE_TITLE),
            (ConfirmKind::Write, WRITE_TITLE),
        ] {
            let ctx = egui::Context::default();
            let mut dialog = dialog_of(kind);
            let text = drawn_text(&shown(&ctx, &mut dialog));
            assert!(
                text.iter().any(|drawn| drawn == heading),
                "{kind:?} {text:?}"
            );
            assert!(
                text.iter().any(|drawn| drawn == "Database: Sales"),
                "{kind:?} {text:?}"
            );
            assert!(
                text.iter().any(|drawn| drawn == "UPDATE is not allowed"),
                "{kind:?} {text:?}"
            );
        }
    }

    // A long script has to fit on the screen, and the cut has to land exactly at SHOWN_LINES: an
    // unconditional `…`, or one line too few, hides the statement the user is approving.
    #[test]
    fn dialog_cuts_the_script_at_ten_lines() {
        for (lines, cut) in [(SHOWN_LINES + 2, true), (SHOWN_LINES, false)] {
            let ctx = egui::Context::default();
            let mut dialog = ConfirmDialog::new(
                script(lines),
                "Sales".to_owned(),
                ConfirmKind::Write,
                "UPDATE is not allowed".to_owned(),
            );
            let drawn = drawn_text(&shown(&ctx, &mut dialog))
                .into_iter()
                .find(|text| text.contains("SELECT 1\n"))
                .expect("the drawn script");
            let last = format!("SELECT {}", lines.min(SHOWN_LINES));
            assert!(drawn.contains(&last), "{drawn}");
            assert_eq!(drawn.ends_with('\u{2026}'), cut, "{drawn}");
            if lines > SHOWN_LINES {
                let first_cut = format!("SELECT {}", SHOWN_LINES + 1);
                assert!(!drawn.contains(&first_cut), "{drawn}");
            }
        }
    }

    /// One frame of the dialog: its answer, and the output a backend would consume.
    fn frame(
        ctx: &egui::Context,
        dialog: &mut ConfirmDialog,
        events: &[egui::Event],
    ) -> (Option<bool>, egui::FullOutput) {
        let mut answer = None;
        let mut output = ctx.run_pass(raw_input(events), |ctx| answer = dialog.show(ctx));
        output.textures_delta.clear();
        (answer, output)
    }

    /// Frames the dialog until it is on screen: egui paints a freshly opened area one frame late,
    /// so the frame that opens it carries no shapes.
    fn shown(ctx: &egui::Context, dialog: &mut ConfirmDialog) -> egui::FullOutput {
        frame(ctx, dialog, &[]);
        frame(ctx, dialog, &[]).1
    }

    /// Presses and releases the left button on the drawn `label`, and returns the dialog's answer.
    fn click(ctx: &egui::Context, dialog: &mut ConfirmDialog, label: &str) -> Option<bool> {
        let center = shown(ctx, dialog)
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()).center())
                }
                _ => None,
            })
            .expect("the drawn label");
        let press = egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let release = egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(ctx, dialog, &[press, release]).0
    }

    /// The text one frame painted, one entry per run of text.
    fn drawn_text(output: &egui::FullOutput) -> Vec<String> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect()
    }

    /// A script of `lines` numbered `SELECT`s, one per line.
    fn script(lines: usize) -> String {
        (1..=lines)
            .map(|line| format!("SELECT {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A dialog as the app would open it for a write on a sensitive database.
    fn dialog() -> ConfirmDialog {
        dialog_of(ConfirmKind::Write)
    }

    /// The same dialog for one kind of question.
    fn dialog_of(kind: ConfirmKind) -> ConfirmDialog {
        ConfirmDialog::new(
            "UPDATE t SET a = 1".to_owned(),
            "Sales".to_owned(),
            kind,
            "UPDATE is not allowed".to_owned(),
        )
    }

    /// A frame on a screen of a fixed size, with `events` as the only input.
    fn raw_input(events: &[egui::Event]) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_max(
                egui::Pos2::ZERO,
                egui::pos2(1200.0, 800.0),
            )),
            events: events.to_vec(),
            ..Default::default()
        }
    }
}
