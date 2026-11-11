use super::*;
use crate::diag;
use crate::engine::Kind as Engine;

/// The bundled script titled `title`.
fn bundled(title: &str) -> String {
    diag::load(Engine::Mssql, None)
        .into_iter()
        .find(|script| script.title == title)
        .map(|script| script.text)
        .expect("a bundled script")
}

/// A press of `key` with `modifiers`.
fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// Opens the palette with Ctrl+P, types `query` and presses Enter.
fn choose(app: &mut App, ctx: &egui::Context, query: &str) {
    frame_of(
        |ui| app.show_search(ui),
        ctx,
        vec![key(egui::Key::P, egui::Modifiers::COMMAND)],
    );
    frame_of(
        |ui| app.show_search(ui),
        ctx,
        vec![egui::Event::Text(query.to_owned())],
    );
    frame_of(
        |ui| app.show_search(ui),
        ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
    );
}

/// A scratch diagnostics directory, removed when dropped, also when a test fails.
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// the palette has to list the scripts and a chosen one has to run as it is on a read-only
// profile: a script that asks for the override there makes the DBA's view a question, and a tab
// bound to no connection runs nowhere.
#[test]
fn choosing_activity_opens_a_tab_of_the_profile_and_runs_it_without_the_override() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "master");
    choose(&mut app, &egui::Context::default(), "diag activ");

    let tab = app.tabs.active();
    assert_eq!(tab.title, "Activity");
    assert_eq!(tab.profile_id, Some(APP_PROFILE));
    assert!(app.confirm.is_none(), "no question is asked");
    assert_eq!(sent_execute(&sent), (bundled("Activity"), false));
}

// a refusal for lack of permission has to name what the script needs: the bare server message
// does not say which grant to ask the DBA for.
#[test]
fn a_permission_refusal_of_a_diagnostic_names_what_it_needs() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Acceptance, true, "master");
    app.apply_palette_action(PaletteAction::Diagnostic("Blocking".to_owned()));

    events
        .send(Event::QueryFailed {
            query_id: link(&app).session.query_id,
            message: "Token error: 'VIEW SERVER STATE permission was denied on object 'server', \
                      database 'master'.' on server example.test executing  on line 1 (code: \
                      300, state: 1, class: 14)"
                .to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert!(status_says(&mut app, "needs VIEW SERVER STATE: "));
}

// the palette reads the user's directory each time it opens: a list read once at startup, or at
// the first Ctrl+P, shows a script dropped there only after a restart.
#[test]
fn a_script_dropped_while_the_app_runs_is_listed_at_the_next_ctrl_p() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Acceptance, true, "master");
    let scratch =
        Scratch(std::env::temp_dir().join(format!("mssql-ui-app-diag-{}", std::process::id())));
    std::fs::create_dir_all(scratch.0.join("mssql")).unwrap();
    app.diagnostics_dir = Some(scratch.0.clone());
    let ctx = egui::Context::default();
    choose(&mut app, &ctx, "diag locks");
    assert_ne!(app.tabs.active().title, "Locks");
    frame_of(|ui| app.show_search(ui), &ctx, vec![esc()]);

    let text = "-- title: Locks\nSELECT 1 AS locks;\n";
    std::fs::write(scratch.0.join("mssql").join("locks.sql"), text).unwrap();
    choose(&mut app, &ctx, "diag locks");

    assert_eq!(app.tabs.active().title, "Locks");
    assert_eq!(sent_execute(&sent), (text.to_owned(), false));
}
