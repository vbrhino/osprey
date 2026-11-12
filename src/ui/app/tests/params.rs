use super::*;
use crate::ui::app::params::{CANCEL, INSERT, RUN};
use crate::ui::editor::{EditorAction, PASTE_WITH_BINDS};

/// Clicks `label` in the window `pane` draws.
fn click(app: &mut App, pane: fn(&mut App, &egui::Context), label: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| pane(app, ui.ctx()), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| pane(app, ui.ctx()), label);
    frame_of(|ui| pane(app, ui.ctx()), &ctx, press_and_release(at));
}

// the values go out as quoted literals in the text the gate and the server see, and the next run
// of the same script starts from what was typed.
#[test]
fn a_script_with_parameters_runs_with_its_values_and_remembers_them() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "reporting");
    let script = "SELECT * FROM t WHERE a = ? AND b = :b AND c = ?";

    app.run_with_parameters(script.to_owned());
    assert!(
        sent.try_recv().is_err(),
        "values are asked for before the run"
    );
    let prompt = app.param_prompt.as_mut().expect("the prompt is open");
    let keys: Vec<&str> = prompt.fields.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["?1", ":b", "?2"]);
    for (field, value) in prompt.fields.iter_mut().zip(["x", "NULL", "2026-11-12"]) {
        field.1 = value.to_owned();
    }
    click(&mut app, App::show_param_prompt, RUN);

    let (sql, _) = sent_execute(&sent);
    assert_eq!(
        sql,
        "SELECT * FROM t WHERE a = 'x' AND b = NULL AND c = CAST('2026-11-12' AS date)"
    );
    finish_query(&mut app, &events);

    app.run_with_parameters(script.to_owned());
    let values: Vec<&str> = app
        .param_prompt
        .as_ref()
        .expect("the prompt is open again")
        .fields
        .iter()
        .map(|(_, value)| value.as_str())
        .collect();
    assert_eq!(values, ["x", "NULL", "2026-11-12"]);
}

// the gate judges the text after the values are in, not the script with its marks: a write is
// still asked about on a connection that asks.
#[test]
fn the_gate_judges_the_filled_in_text() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    app.run_with_parameters("DELETE FROM t WHERE a = ?".to_owned());
    app.param_prompt.as_mut().expect("prompt").fields[0].1 = "1".to_owned();
    click(&mut app, App::show_param_prompt, RUN);

    assert!(app.confirm.is_some(), "the delete is asked about");
    assert!(no_run_sent(&sent), "nothing ran before the answer");
}

// a script without parameters must not stop at an empty prompt, and a `?` in a string is no
// parameter.
#[test]
fn a_script_without_parameters_runs_at_once() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "reporting");

    app.run_with_parameters("SELECT 'why?'".to_owned());

    assert!(app.param_prompt.is_none());
    assert_eq!(sent_execute(&sent).0, "SELECT 'why?'");
}

// Insert puts the runnable statement where the cursor is; a log with no SQL leaves the window
// open with the reason.
#[test]
fn paste_with_binds_inserts_the_statement_or_says_why_not() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.open_binds_prompt();
    click(&mut app, App::show_binds_prompt, INSERT);
    assert!(
        app.binds_prompt
            .as_ref()
            .expect("still open")
            .error
            .is_some(),
        "an empty log is explained"
    );

    app.binds_prompt.as_mut().expect("open").log =
        "select 1 where a = ?\nbinding parameter [1] as [VARCHAR] - [x]".to_owned();
    click(&mut app, App::show_binds_prompt, INSERT);

    assert!(app.binds_prompt.is_none());
    assert_eq!(app.tabs.active().editor.text, "select 1 where a = 'x'");
}

// Cancel must cost nothing: a script that ran anyway sent text the user backed out of.
#[test]
fn cancelling_the_prompt_runs_nothing() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "reporting");
    app.run_with_parameters("SELECT ?".to_owned());

    click(&mut app, App::show_param_prompt, CANCEL);

    assert!(app.param_prompt.is_none());
    assert!(no_run_sent(&sent));
}

// the buttons and the run key must reach the app: a run that skipped the parameters sent marks.
#[test]
fn the_editor_button_opens_the_bind_window_and_run_asks_for_values() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "reporting");
    app.tabs.active().editor.text = "SELECT ?".to_owned();
    let ctx = egui::Context::default();
    let mut asked = None;
    frame_of(|ui| asked = app.show_editor(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| asked = app.show_editor(ui), "Run");
    frame_of(
        |ui| asked = app.show_editor(ui),
        &ctx,
        press_and_release(at),
    );
    assert_eq!(asked, Some(EditorAction::Run("SELECT ?".to_owned())));
    let at = text_center(&ctx, |ui| asked = app.show_editor(ui), PASTE_WITH_BINDS);
    frame_of(
        |ui| asked = app.show_editor(ui),
        &ctx,
        press_and_release(at),
    );
    assert_eq!(asked, Some(EditorAction::PasteWithBinds));
}
