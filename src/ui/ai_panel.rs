//! The AI panel: the question, the answer streaming in, and the SQL of that answer.

use crate::ai::runner::AiEvent;
use crate::ai::tasks::{Task, sql_blocks};
use crate::store::ai::AiProvider;

/// Shown in place of the controls while no AI command is configured.
const NO_PROVIDERS: &str = "Configure an AI command in Settings";

/// Shown in the question box while it is empty.
const QUESTION_HINT: &str = "ask in plain words — Ctrl+Enter asks";

/// Button that sends the question in the box.
const ASK: &str = "Ask";
/// Button that asks what the editor's SQL does.
const EXPLAIN: &str = "Explain";
/// Button that asks for a faster equivalent of the editor's SQL.
const OPTIMIZE: &str = "Optimize";
/// Button that asks for the editor's SQL, formatted.
const FORMAT: &str = "Format";
/// Button that asks for SQL that no longer causes the last error.
const FIX_ERROR: &str = "Fix error";
/// Button that stops the request being followed.
const CANCEL: &str = "Cancel";
/// Checkbox deciding whether the rows of the last result set go along.
const INCLUDE_RESULTS: &str = "include results";
/// Button that puts a SQL block after the editor's SQL.
const INSERT: &str = "Insert";
/// Button that puts a SQL block in the editor in place of its SQL.
const REPLACE: &str = "Replace";
/// Button that runs a SQL block through the normal run gate.
const RUN: &str = "Run";

/// Shown on the combo while no provider on the list can be asked.
const NO_PROVIDER: &str = "no provider";

/// Stable id of the question box: its focus decides who gets Ctrl+Enter.
const QUESTION_ID: &str = "ai-question";

/// Stable id of the provider combo.
const PROVIDER_ID: &str = "ai-provider";

/// Rows of the question box.
const QUESTION_ROWS: usize = 4;

/// Most rows a code box of one SQL block gets.
const BLOCK_ROWS: usize = 10;

/// What the app should do because of what the user did in the panel.
#[derive(Clone, Debug, PartialEq)]
pub enum AiAction {
    /// Ask `provider_id` to do `task` for the state of the editor.
    Request {
        /// What the provider is asked to do.
        task: Task,
        /// Whether the rows of the last result set go along with the request.
        include_rows: bool,
        /// Provider to ask, one of the ids the app passed to the panel.
        provider_id: i64,
    },
    /// Stop the request the panel is following.
    Cancel,
    /// Put this SQL after the SQL in the editor.
    Insert(String),
    /// Put this SQL in the editor in place of what is there.
    Replace(String),
    /// Run this SQL through the normal run gate.
    Run(String),
}

/// The AI panel: a question, the answer streaming in, and what to do with its SQL.
#[derive(Default)]
pub struct AiPanel {
    input: String,
    answer: String,
    /// The request being followed; None while nothing runs.
    request_id: Option<u64>,
    /// Whether the rows of the last result set go along with the next request.
    include_rows: bool,
    /// The provider the combo holds; None while the list holds none it can ask.
    provider: Option<i64>,
    /// Why the last request failed, shown in red until the next request starts.
    failure: Option<String>,
}

impl AiPanel {
    /// A panel with an empty question, no answer, and no provider selected yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Follows the answer of the request being followed: chunks append to it, `Done` and `Failed`
    /// end it, events of any other request are ignored.
    pub fn apply(&mut self, ev: &AiEvent) {
        match ev {
            AiEvent::Chunk { request_id, text } if Some(*request_id) == self.request_id => {
                self.answer.push_str(text);
            }
            AiEvent::Done { request_id } if Some(*request_id) == self.request_id => {
                self.request_id = None;
            }
            AiEvent::Failed {
                request_id,
                message,
            } if Some(*request_id) == self.request_id => {
                self.request_id = None;
                self.failure = Some(message.clone());
            }
            _ => {}
        }
    }

    /// Starts following request `request_id`: the answer starts empty, the failure of the previous
    /// request is gone, and `include results` goes back to off.
    pub fn started(&mut self, request_id: u64) {
        self.request_id = Some(request_id);
        self.answer.clear();
        self.failure = None;
        self.include_rows = false;
    }

    /// The panel: provider, question, task buttons, and the answer with its SQL blocks.
    ///
    /// `providers` are the ones this profile may use, `has_error` whether the session has an error
    /// for `Fix error` to fix.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        providers: &[&AiProvider],
        has_error: bool,
    ) -> Option<AiAction> {
        if providers.is_empty() {
            ui.weak(NO_PROVIDERS);
            return None;
        }
        self.select_provider(providers);
        let pressed = self.show_controls(ui, providers, has_error);
        let request = action(&pressed, &self.input, self.provider, self.include_rows);
        let block = self.show_answer(ui);
        request.or(block)
    }

    /// The provider the combo holds: the one selected while it is still on the list, else the
    /// default of the list, else its first entry.
    fn select_provider(&mut self, providers: &[&AiProvider]) {
        self.provider = self
            .provider
            .filter(|id| providers.iter().any(|provider| provider.id == Some(*id)))
            .or_else(|| {
                providers
                    .iter()
                    .find(|provider| provider.is_default)
                    .or(providers.first())
                    .and_then(|provider| provider.id)
            });
    }

    /// The combo, the question box, the task buttons and the row flag; which buttons were used.
    fn show_controls(
        &mut self,
        ui: &mut egui::Ui,
        providers: &[&AiProvider],
        has_error: bool,
    ) -> Buttons {
        let running = self.request_id.is_some();
        self.show_provider(ui, providers);

        // The shortcut is consumed while the question box has focus, so the editor never sees it,
        // and it counts no further than the Ask button is usable, so it cannot start a second
        // request on top of the one being followed.
        let question = ui.make_persistent_id(QUESTION_ID);
        let focused = ui.ctx().memory(|memory| memory.has_focus(question));
        let shortcut = egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::Enter);
        let asked_by_key = focused && ui.input_mut(|input| input.consume_shortcut(&shortcut));

        ui.add(
            egui::TextEdit::multiline(&mut self.input)
                .id_salt(QUESTION_ID)
                .hint_text(QUESTION_HINT)
                .desired_width(f32::INFINITY)
                .desired_rows(QUESTION_ROWS),
        );

        let usable = usable(&self.input, self.provider, has_error, running);
        let mut pressed = Buttons::default();
        ui.horizontal(|ui| {
            let asked = click_button(ui, ASK, usable.ask);
            pressed.ask = usable.ask && (asked || asked_by_key);
            pressed.explain = click_button(ui, EXPLAIN, usable.explain);
            pressed.optimize = click_button(ui, OPTIMIZE, usable.optimize);
            pressed.format = click_button(ui, FORMAT, usable.format);
            pressed.fix = click_button(ui, FIX_ERROR, usable.fix);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pressed.cancel = click_button(ui, CANCEL, usable.cancel);
            });
        });
        pressed
    }

    /// The provider combo and the `include results` checkbox.
    fn show_provider(&mut self, ui: &mut egui::Ui, providers: &[&AiProvider]) {
        let selected = providers
            .iter()
            .find(|provider| provider.id == self.provider)
            .map_or(NO_PROVIDER, |provider| provider.name.as_str());
        egui::ComboBox::from_id_salt(PROVIDER_ID)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for provider in providers {
                    ui.selectable_value(&mut self.provider, provider.id, provider.name.as_str());
                }
            });
        ui.checkbox(&mut self.include_rows, INCLUDE_RESULTS);
    }

    /// The failure of the last request in red, the answer as text, and a code box per SQL block.
    fn show_answer(&mut self, ui: &mut egui::Ui) -> Option<AiAction> {
        if let Some(failure) = &self.failure {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, failure);
        }
        if self.answer.is_empty() {
            return None;
        }
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(&self.answer);
                let mut asked = None;
                for block in sql_blocks(&self.answer) {
                    ui.separator();
                    asked = asked.or(show_block(ui, &block));
                }
                asked
            })
            .inner
    }
}

/// The panel's buttons: which are usable this frame, and which of those the user used.
#[derive(Default)]
struct Buttons {
    ask: bool,
    explain: bool,
    optimize: bool,
    format: bool,
    fix: bool,
    cancel: bool,
}

/// What the buttons can do: no task without a provider or while a request runs, `Ask` only with a
/// question, `Fix error` only with an error to fix, `Cancel` only while a request runs.
fn usable(input: &str, provider: Option<i64>, has_error: bool, running: bool) -> Buttons {
    let sendable = provider.is_some() && !running;
    Buttons {
        ask: sendable && !input.trim().is_empty(),
        explain: sendable,
        optimize: sendable,
        format: sendable,
        fix: sendable && has_error,
        cancel: running,
    }
}

/// One button of the panel: true when it is enabled and was clicked.
fn click_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(label)).clicked()
}

/// What the presses mean: `Cancel` first, else the first pressed task, asked of the selected
/// provider with the row flag of this frame.
fn action(
    pressed: &Buttons,
    input: &str,
    provider: Option<i64>,
    include_rows: bool,
) -> Option<AiAction> {
    if pressed.cancel {
        return Some(AiAction::Cancel);
    }
    let task = pressed_task(pressed, input)?;
    Some(AiAction::Request {
        task,
        include_rows,
        provider_id: provider?,
    })
}

/// The task of the first pressed task button; `Ask` carries the question without the whitespace
/// around it, and nothing when the box holds only whitespace.
fn pressed_task(pressed: &Buttons, input: &str) -> Option<Task> {
    if pressed.ask {
        let question = input.trim();
        return (!question.is_empty()).then(|| Task::Ask(question.to_owned()));
    }
    if pressed.explain {
        return Some(Task::Explain);
    }
    if pressed.optimize {
        return Some(Task::Optimize);
    }
    if pressed.format {
        return Some(Task::Format);
    }
    pressed.fix.then_some(Task::FixError)
}

/// One SQL block of the answer: its code and the three things to do with it.
fn show_block(ui: &mut egui::Ui, block: &str) -> Option<AiAction> {
    let mut code = block;
    ui.add(
        egui::TextEdit::multiline(&mut code)
            .code_editor()
            .interactive(false)
            .desired_width(f32::INFINITY)
            .desired_rows(block.lines().count().min(BLOCK_ROWS)),
    );
    let mut action = None;
    ui.horizontal(|ui| {
        if ui.button(INSERT).clicked() {
            action = Some(AiAction::Insert(block.to_owned()));
        }
        if ui.button(REPLACE).clicked() {
            action = Some(AiAction::Replace(block.to_owned()));
        }
        if ui.button(RUN).clicked() {
            action = Some(AiAction::Run(block.to_owned()));
        }
    });
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A configured provider, as the store holds it.
    fn provider(id: i64, name: &str, is_default: bool) -> AiProvider {
        AiProvider {
            id: Some(id),
            name: name.to_owned(),
            program: "claude".to_owned(),
            args: vec!["-p".to_owned()],
            local: !is_default,
            share_server: false,
            share_error: false,
            is_default,
        }
    }

    /// A panel following request 1, with a question typed in and nothing running around it.
    fn asking() -> AiPanel {
        let mut panel = AiPanel::new();
        panel.input = "which orders are late?".to_owned();
        panel.started(1);
        panel
    }

    /// One panel on one provider the profile may use, ready to be asked.
    fn asked_of() -> (AiPanel, egui::Context, Vec<AiProvider>) {
        (
            AiPanel::new(),
            egui::Context::default(),
            vec![provider(1, "local-model", true)],
        )
    }

    /// One frame of the panel: the action it asked for and what it drew.
    ///
    /// `focused` first gives the question box the keyboard, `has_error` whether the session has an
    /// error for `Fix error` to fix.
    fn frame(
        panel: &mut AiPanel,
        ctx: &egui::Context,
        events: impl IntoIterator<Item = egui::Event>,
        focused: bool,
        has_error: bool,
        providers: &[&AiProvider],
    ) -> (Option<AiAction>, egui::FullOutput) {
        let mut asked = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: events.into_iter().collect(),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200.0, 2000.0),
                )),
                ..Default::default()
            },
            |ui| {
                if focused {
                    let question = ui.make_persistent_id(QUESTION_ID);
                    ui.ctx().memory_mut(|memory| memory.request_focus(question));
                }
                asked = panel.show(ui, providers, has_error);
            },
        );
        output.textures_delta.clear();
        (asked, output)
    }

    /// The text shapes drawn with exactly this galley text, in draw order.
    fn drawn(output: &egui::FullOutput, text: &str) -> Vec<egui::epaint::TextShape> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) if shape.galley.text() == text => Some(shape.clone()),
                _ => None,
            })
            .collect()
    }

    /// Press and release on the `index`th widget drawn with this label: one click on it.
    fn click(output: &egui::FullOutput, label: &str, index: usize) -> Vec<egui::Event> {
        let shape = drawn(output, label)
            .into_iter()
            .nth(index)
            .unwrap_or_else(|| panic!("`{label}` is not drawn {index}+ times"));
        let pos = shape.pos + shape.galley.rect.center().to_vec2();
        [
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
        .to_vec()
    }

    /// The Ctrl+Enter key press.
    fn ctrl_enter() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::CTRL,
        }
    }

    // The panel follows one request: a chunk of the request it replaced, or of one the app has not
    // told it about, would mix two answers into one and offer the user the wrong SQL.
    #[test]
    fn apply_appends_only_chunks_of_the_current_request() {
        let mut panel = asking();
        panel.apply(&AiEvent::Chunk {
            request_id: 0,
            text: "old".to_owned(),
        });
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "here".to_owned(),
        });
        panel.apply(&AiEvent::Chunk {
            request_id: 2,
            text: "later".to_owned(),
        });
        assert_eq!(panel.answer, "here");
    }

    // The runner reports the request it replaced as Done or Failed of its own id: taken for the
    // current one, it would end the live request and freeze its answer.
    #[test]
    fn an_end_of_another_request_does_not_end_the_current_one() {
        let mut panel = asking();
        panel.apply(&AiEvent::Done { request_id: 0 });
        panel.apply(&AiEvent::Failed {
            request_id: 0,
            message: "cancelled".to_owned(),
        });
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "still answering".to_owned(),
        });
        assert_eq!(panel.answer, "still answering");
        assert_eq!(panel.request_id, Some(1));
        assert_eq!(panel.failure, None);
    }

    // A chunk still in the pipes after Done belongs to an answer that is over: appending it would
    // change the SQL blocks under the buttons the user is already clicking.
    #[test]
    fn done_ends_the_request_and_a_late_chunk_is_dropped() {
        let mut panel = asking();
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "```sql\nSELECT 1".to_owned(),
        });
        panel.apply(&AiEvent::Done { request_id: 1 });
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "\n```".to_owned(),
        });
        assert_eq!(panel.answer, "```sql\nSELECT 1");
        assert_eq!(panel.request_id, None);
    }

    // A failure has to end the request and stay on screen: a panel still following it keeps its
    // Cancel usable and its task buttons dead, and a failure nobody can read explains nothing.
    #[test]
    fn failed_ends_the_request_and_keeps_its_message() {
        let mut panel = asking();
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "thinking".to_owned(),
        });
        panel.apply(&AiEvent::Failed {
            request_id: 1,
            message: "exit status 1".to_owned(),
        });
        assert_eq!(panel.request_id, None);
        assert_eq!(panel.failure.as_deref(), Some("exit status 1"));
        assert_eq!(panel.answer, "thinking");
    }

    // The answer and the failure of the previous question must not sit above the new one, and the
    // row flag is single-use: left on, result rows would travel with every later request too.
    #[test]
    fn started_clears_the_previous_answer_and_the_row_flag() {
        let mut panel = asking();
        panel.include_rows = true;
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "old answer".to_owned(),
        });
        panel.apply(&AiEvent::Failed {
            request_id: 1,
            message: "timeout".to_owned(),
        });

        panel.started(2);
        assert_eq!(panel.answer, "");
        assert_eq!(panel.failure, None);
        assert!(!panel.include_rows);
        assert_eq!(panel.request_id, Some(2));
    }

    // `Fix error` is only about an error: enabled without one it asks the provider to fix nothing,
    // disabled with one the button the story asks for is missing.
    #[test]
    fn fix_error_is_usable_only_with_an_error() {
        assert!(!usable("why?", Some(1), false, false).fix);
        assert!(usable("why?", Some(1), true, false).fix);
    }

    // While a request runs only Cancel is usable: a second task pressed then starts a second
    // command while the panel still follows the id of the first.
    #[test]
    fn running_leaves_only_cancel_usable() {
        let idle = usable("why?", Some(1), true, false);
        assert!(idle.ask && idle.explain && idle.optimize && idle.format && idle.fix);
        assert!(!idle.cancel);

        let busy = usable("why?", Some(1), true, true);
        assert!(
            !busy.ask && !busy.explain && !busy.optimize && !busy.format && !busy.fix,
            "the task buttons wait for the running request"
        );
        assert!(busy.cancel);
    }

    // A question of only spaces and a panel without a provider must send nothing: the first makes
    // the provider answer an empty task, the second has no command to run at all.
    #[test]
    fn a_blank_question_or_a_missing_provider_allows_no_task() {
        let blank = usable("  \n ", Some(1), false, false);
        assert!(!blank.ask);
        assert!(
            blank.explain,
            "the other tasks do not need the question box"
        );

        let none = usable("why?", None, true, false);
        assert!(
            !none.ask && !none.explain && !none.optimize && !none.format && !none.fix,
            "no provider means no request"
        );
        assert!(!none.cancel, "and nothing running to cancel");
    }

    // Each button asks for its own task: one swapped arm sends the Optimize prompt under the
    // Format button and the user gets a rewritten query where they wanted indentation. Two presses
    // in one frame take the first button, or the answer depends on the order events arrive in.
    #[test]
    fn each_button_asks_for_its_own_task() {
        let asked = |buttons| {
            action(&buttons, "why?", Some(7), false).map(|action| match action {
                AiAction::Request { task, .. } => task,
                other => panic!("a task button asks for a request, not {other:?}"),
            })
        };
        assert_eq!(
            asked(Buttons {
                ask: true,
                ..Buttons::default()
            }),
            Some(Task::Ask("why?".to_owned()))
        );
        assert_eq!(
            asked(Buttons {
                explain: true,
                ..Buttons::default()
            }),
            Some(Task::Explain)
        );
        assert_eq!(
            asked(Buttons {
                optimize: true,
                ..Buttons::default()
            }),
            Some(Task::Optimize)
        );
        assert_eq!(
            asked(Buttons {
                format: true,
                ..Buttons::default()
            }),
            Some(Task::Format)
        );
        assert_eq!(
            asked(Buttons {
                fix: true,
                ..Buttons::default()
            }),
            Some(Task::FixError)
        );
        assert_eq!(
            asked(Buttons {
                explain: true,
                format: true,
                ..Buttons::default()
            }),
            Some(Task::Explain),
            "the first button wins"
        );
        assert_eq!(
            asked(Buttons::default()),
            None,
            "a frame without a press asks for nothing"
        );
    }

    // The provider gets the question without the whitespace around it, and a press on a box of
    // only spaces asks for nothing rather than an empty question.
    #[test]
    fn ask_carries_the_trimmed_question() {
        let buttons = Buttons {
            ask: true,
            ..Buttons::default()
        };
        assert_eq!(
            action(&buttons, "  which orders\n are late? \n", Some(7), false),
            Some(AiAction::Request {
                task: Task::Ask("which orders\n are late?".to_owned()),
                include_rows: false,
                provider_id: 7,
            })
        );
        assert_eq!(action(&buttons, "   \n ", Some(7), false), None);
    }

    // Cancel wins over a task pressed in the same frame: turning it into a request would queue a
    // second command instead of killing the running one.
    #[test]
    fn cancel_presses_cancel() {
        assert_eq!(
            action(
                &Buttons {
                    ask: true,
                    cancel: true,
                    ..Buttons::default()
                },
                "why?",
                Some(7),
                false
            ),
            Some(AiAction::Cancel)
        );
    }

    // The default provider is preselected, and a provider that left the list (deleted, or not
    // allowed by the profile any more) must not stay selected: the app would be told to run a
    // command it never offered. A provider without a stored id cannot be asked at all.
    #[test]
    fn the_default_provider_is_preselected_and_a_gone_one_is_replaced() {
        let local = provider(1, "local-model", false);
        let cloud = provider(2, "cloud-model", true);
        let list = [&local, &cloud];

        let mut panel = AiPanel::new();
        panel.select_provider(&list);
        assert_eq!(panel.provider, Some(2), "the default of the list");

        panel.provider = Some(9);
        panel.select_provider(&list);
        assert_eq!(
            panel.provider,
            Some(2),
            "a provider off the list is replaced"
        );

        let only_local = [&local];
        panel.select_provider(&only_local);
        assert_eq!(
            panel.provider,
            Some(1),
            "the selection survives a narrower list"
        );

        let mut panel = AiPanel::new();
        panel.select_provider(&only_local);
        assert_eq!(panel.provider, Some(1), "no default means the first entry");

        let unsaved = AiProvider {
            id: None,
            ..provider(0, "not saved yet", true)
        };
        panel.select_provider(&[&unsaved]);
        assert_eq!(
            panel.provider, None,
            "a provider with no id cannot be asked"
        );
    }

    // Ctrl+Enter belongs to the question box only: consumed while another widget has focus it
    // steals the editor's run shortcut, ignored in the box it leaves the shortcut of the story dead.
    #[test]
    fn ctrl_enter_asks_only_while_the_question_box_has_focus() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.input = "which orders are late?".to_owned();

        let (asked, _) = frame(&mut panel, &ctx, [ctrl_enter()], true, false, &list);
        assert_eq!(
            asked,
            Some(AiAction::Request {
                task: Task::Ask("which orders are late?".to_owned()),
                include_rows: false,
                provider_id: 1,
            })
        );

        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.input = "which orders are late?".to_owned();
        let (asked, _) = frame(&mut panel, &ctx, [ctrl_enter()], false, false, &list);
        assert_eq!(asked, None, "the editor keeps Ctrl+Enter");
    }

    // Ctrl+Enter may not get past the gating of the Ask button: with a request running, or an empty
    // box, the key would start a second command the app then follows instead of the first. The key
    // is still taken from the frame, so it neither types a newline nor reaches the editor.
    #[test]
    fn ctrl_enter_starts_no_second_request() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        let mut running = asking();
        let (asked, _) = frame(&mut running, &ctx, [ctrl_enter()], true, false, &list);
        assert_eq!(asked, None, "a request is already running");
        assert_eq!(
            running.input, "which orders are late?",
            "the key is consumed"
        );

        let (asked, _) = frame(&mut panel, &ctx, [ctrl_enter()], true, false, &list);
        assert_eq!(asked, None, "the question box is empty");
        assert_eq!(panel.input, "", "and not a newline either");
    }

    // `Fix error` is only there when the session has an error: the flag has to reach the panel
    // through `show`, or the button is dead on a failed query and alive on a clean one.
    #[test]
    fn fix_error_needs_the_error_of_the_session() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.input = "why did that fail?".to_owned();

        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Fix error", 0),
            false,
            false,
            &list,
        );
        assert_eq!(asked, None, "nothing to fix");

        let (_, output) = frame(&mut panel, &ctx, [], false, true, &list);
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Fix error", 0),
            false,
            true,
            &list,
        );
        assert_eq!(
            asked,
            Some(AiAction::Request {
                task: Task::FixError,
                include_rows: false,
                provider_id: 1,
            })
        );
    }

    // The combo lists only the providers the app passed (the profile may not use others) and its
    // choice has to reach the request: a combo bound to the wrong field asks a provider the user
    // never picked.
    #[test]
    fn the_combo_lists_the_allowed_providers_and_reaches_the_request() {
        let local = provider(1, "local-model", false);
        let cloud = provider(2, "cloud-model", true);
        let list = [&local, &cloud];
        let ctx = egui::Context::default();
        let mut panel = AiPanel::new();
        panel.input = "which orders are late?".to_owned();

        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        assert_eq!(
            drawn(&output, "cloud-model").len(),
            1,
            "the default is preselected"
        );
        assert!(
            drawn(&output, "local-model").is_empty(),
            "only the closed combo is drawn: the other provider is on the list, waiting"
        );

        frame(
            &mut panel,
            &ctx,
            click(&output, "cloud-model", 0),
            false,
            false,
            &list,
        );
        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        assert_eq!(
            drawn(&output, "local-model").len(),
            1,
            "the open combo lists every allowed provider"
        );

        let (picked, output) = frame(
            &mut panel,
            &ctx,
            click(&output, "local-model", 0),
            false,
            false,
            &list,
        );
        assert_eq!(picked, None, "choosing a provider asks for nothing yet");

        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Ask", 0),
            false,
            false,
            &list,
        );
        assert_eq!(
            asked,
            Some(AiAction::Request {
                task: Task::Ask("which orders are late?".to_owned()),
                include_rows: false,
                provider_id: 1,
            }),
            "the request goes to the provider picked from the combo"
        );
    }

    // `include results` starts off, what the user ticks has to reach the request, and it has to be
    // off again for the next one: rows would otherwise leave the machine with every later question.
    #[test]
    fn the_row_flag_travels_with_the_request_and_resets() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.input = "which orders are late?".to_owned();

        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        let (asked, output) = frame(
            &mut panel,
            &ctx,
            click(&output, "Ask", 0),
            false,
            false,
            &list,
        );
        assert_eq!(
            asked.map(|action| match action {
                AiAction::Request { include_rows, .. } => include_rows,
                other => panic!("Ask asks for a request, not {other:?}"),
            }),
            Some(false),
            "off by default"
        );

        let (ticked, output) = frame(
            &mut panel,
            &ctx,
            click(&output, INCLUDE_RESULTS, 0),
            false,
            false,
            &list,
        );
        assert_eq!(ticked, None, "ticking the box asks for nothing");
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Ask", 0),
            false,
            false,
            &list,
        );
        assert_eq!(
            asked.map(|action| match action {
                AiAction::Request { include_rows, .. } => include_rows,
                other => panic!("Ask asks for a request, not {other:?}"),
            }),
            Some(true),
            "the tick reaches the request"
        );

        panel.started(2);
        panel.apply(&AiEvent::Done { request_id: 2 });
        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Ask", 0),
            false,
            false,
            &list,
        );
        assert_eq!(
            asked.map(|action| match action {
                AiAction::Request { include_rows, .. } => include_rows,
                other => panic!("Ask asks for a request, not {other:?}"),
            }),
            Some(false),
            "off again for the next request"
        );
    }

    // One code box per SQL block, and its buttons carry that block: swapped variants, or every
    // button emitting the same block, puts another query in the editor than the one under the
    // button the user clicked.
    #[test]
    fn each_block_button_carries_its_own_block() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.started(1);
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: "first:\n```sql\nSELECT 1\n```\nsecond:\n```sql\nSELECT 2\n```".to_owned(),
        });
        panel.apply(&AiEvent::Done { request_id: 1 });

        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        assert_eq!(drawn(&output, "Run").len(), 2, "one code box per block");
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Insert", 0),
            false,
            false,
            &list,
        );
        assert_eq!(asked, Some(AiAction::Insert("SELECT 1".to_owned())));
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Replace", 0),
            false,
            false,
            &list,
        );
        assert_eq!(asked, Some(AiAction::Replace("SELECT 1".to_owned())));
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Run", 1),
            false,
            false,
            &list,
        );
        assert_eq!(asked, Some(AiAction::Run("SELECT 2".to_owned())));
    }

    // The blocks come from `sql_blocks` on the text so far: waiting for the closing fence, or for
    // Done, keeps the user staring at an answer they cannot use until the command is finished.
    #[test]
    fn a_block_is_offered_while_the_answer_is_streaming() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.started(1);
        let answer = "Sure:\n```sql\nSELECT id\nFROM orders";
        panel.apply(&AiEvent::Chunk {
            request_id: 1,
            text: answer.to_owned(),
        });

        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        assert_eq!(
            drawn(&output, answer).len(),
            1,
            "the answer so far is shown as text"
        );
        let (asked, _) = frame(
            &mut panel,
            &ctx,
            click(&output, "Insert", 0),
            false,
            false,
            &list,
        );
        assert_eq!(
            asked,
            Some(AiAction::Insert("SELECT id\nFROM orders".to_owned())),
            "its open block is already there"
        );
    }

    // A failure is the only explanation the user gets, so it is shown in the error colour, and the
    // next request has to clear it: a red line over a fresh answer reads as a new failure.
    #[test]
    fn a_failure_is_shown_in_red_until_the_next_request() {
        let (mut panel, ctx, providers) = asked_of();
        let list = providers.iter().collect::<Vec<&AiProvider>>();
        panel.started(1);
        panel.apply(&AiEvent::Failed {
            request_id: 1,
            message: "exit status 1".to_owned(),
        });

        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        let failure = drawn(&output, "exit status 1")
            .pop()
            .expect("the failure is shown");
        assert_eq!(
            failure.galley.job.sections[0].format.color,
            ctx.global_style().visuals.error_fg_color,
            "shown in red"
        );

        panel.started(2);
        let (_, output) = frame(&mut panel, &ctx, [], false, false, &list);
        assert!(
            drawn(&output, "exit status 1").is_empty(),
            "the next request clears it"
        );
    }

    // With nothing configured the panel has to say what to do about it, and ask for nothing:
    // otherwise it is a silent row of dead buttons.
    #[test]
    fn no_providers_says_to_configure_one() {
        let (mut panel, ctx, _) = asked_of();
        let (asked, output) = frame(&mut panel, &ctx, [], false, false, &[]);
        assert_eq!(asked, None);
        assert_eq!(drawn(&output, NO_PROVIDERS).len(), 1);
    }
}
