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

// the palette has to list the scripts and a chosen one has to run as it is on a read-only
// profile: a script that asks for the override there makes the DBA's view a question, and a tab
// bound to no connection runs nowhere.
#[test]
fn choosing_activity_opens_a_tab_of_the_profile_and_runs_it_without_the_override() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "master");
    let ctx = egui::Context::default();
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::P, egui::Modifiers::COMMAND)],
    );
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![egui::Event::Text("diag activ".to_owned())],
    );
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
    );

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
