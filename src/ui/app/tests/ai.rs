use super::*;

/// A provider as the settings window saves it: `name`, starting `program`, flagged `local`.
fn provider(name: &str, program: &str, local: bool) -> AiProvider {
    AiProvider {
        id: None,
        name: name.to_owned(),
        program: program.to_owned(),
        args: vec!["-p".to_owned()],
        local,
        is_default: false,
    }
}

/// Puts `providers` in the store and reads them back into the app, as a settings save does.
fn seed_providers(app: &mut App, providers: &[AiProvider]) {
    for provider in providers {
        store(app)
            .save_ai_provider(provider)
            .expect("provider saved");
    }
    app.reload_ai_providers();
}

/// The id the store gave the provider named `name`.
fn provider_id(app: &App, name: &str) -> i64 {
    store(app)
        .ai_providers()
        .expect("the providers are read")
        .into_iter()
        .find(|provider| provider.name == name)
        .expect("the provider is in the store")
        .id
        .expect("a saved provider has an id")
}

/// The `Run` the AI thread was sent: the id it answers under and the prompt it carries.
fn sent_request(sent: &Receiver<AiCommand>) -> (u64, String) {
    match sent.try_recv() {
        Ok(AiCommand::Run {
            request_id, prompt, ..
        }) => (request_id, prompt),
        Ok(_) => panic!("a request sends AiCommand::Run"),
        Err(_) => panic!("the app sent no AI request"),
    }
}

/// Asks the app to explain the buffer of the tab on screen and hands back the prompt it sent; the
/// store holds one provider, named `here`.
fn asked_prompt(app: &mut App, sent: &Receiver<AiCommand>, include_rows: bool) -> String {
    app.apply_ai_action(AiAction::Request {
        task: Task::Explain,
        include_rows,
        provider_id: provider_id(app, "here"),
    });
    sent_request(sent).1
}

/// A frame of the panels with the AI tab on screen.
fn ai_frame(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    app.side = Side::Ai;
    frame_of(|ui| app.show_panels(ui), ctx, Vec::new())
}

/// Connects the test app to a profile that only allows AI commands running on this machine.
fn connect_local_only(app: &mut App) {
    connect_as(app, Environment::Test, false, "reporting");
    app.connected
        .as_mut()
        .expect("the profile of the connection")
        .ai_local_only = true;
}

// the side panel holds two panels: without its tabs the log can never be left for the AI panel,
// and a tab that only goes one way leaves the log behind for good.
#[test]
fn the_side_panel_switches_between_the_log_and_the_ai_panel() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    let ctx = egui::Context::default();
    assert!(
        names(
            &frame_of(|ui| app.show_panels(ui), &ctx, Vec::new()),
            "filter queries"
        ),
        "the log starts on screen"
    );

    let ai = text_center(&ctx, |ui| app.show_panels(ui), AI_TAB);
    let drawn = frame_of(|ui| app.show_panels(ui), &ctx, click_in(ai));
    assert!(
        names(&drawn, "Configure an AI command in Settings"),
        "{drawn:?}"
    );
    assert!(!names(&drawn, "filter queries"), "the log is off screen");

    let history = text_center(&ctx, |ui| app.show_panels(ui), HISTORY_TAB);
    let drawn = frame_of(|ui| app.show_panels(ui), &ctx, click_in(history));
    assert!(names(&drawn, "filter queries"), "{drawn:?}");
}

// the panel is handed only the providers this profile may ask: with the whole list in front of the
// combo, a local-only profile picks a command that ships the prompt off the machine.
#[test]
fn a_local_only_profile_lists_only_the_providers_that_run_here() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_local_only(&mut app);
    seed_providers(
        &mut app,
        &[
            provider("here", "qwen", true),
            provider("cloud", "claude", false),
        ],
    );

    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(names(&drawn, "here"), "the combo holds {drawn:?}");
    assert!(
        !names(&drawn, "cloud"),
        "a provider that leaves the machine is not offered"
    );
}

// the combo is not the only door to a request: a provider the profile may not use is refused
// before a context is read or a command started, so nothing of this session reaches it.
#[test]
fn a_local_only_profile_refuses_a_non_local_provider_before_anything_runs() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_local_only(&mut app);
    seed_providers(
        &mut app,
        &[
            provider("here", "qwen", true),
            provider("cloud", "claude", false),
        ],
    );

    app.apply_ai_action(AiAction::Request {
        task: Task::Explain,
        include_rows: false,
        provider_id: provider_id(&app, "cloud"),
    });

    assert!(
        ai_sent.try_recv().is_err(),
        "the AI thread is started for nothing"
    );
    assert!(
        names(&texts(|ui| app.show_status(ui)), LOCAL_ONLY),
        "the refusal is not said"
    );
}

// the prompt is built from the tab on screen and the catalog of the database queries run in:
// without the schema the provider invents tables, without the buffer it answers another tab.
#[test]
fn a_request_carries_the_buffer_and_the_schema_of_its_database() {
    let (mut app, _sent, events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs
        .active()
        .editor
        .set_text("SELECT id FROM dbo.Orders".to_owned());

    let prompt = asked_prompt(&mut app, &ai_sent, false);
    assert!(
        prompt.contains("SELECT id FROM dbo.Orders"),
        "the prompt holds {prompt}"
    );
    assert!(
        prompt.contains("CREATE TABLE [dbo].[Orders] ([id] int)"),
        "the prompt holds {prompt}"
    );
}

// rows leave the machine only under `include results`: without the tick the prompt may hold no
// row of the last result set, not even a section saying it was left out.
#[test]
fn without_include_results_the_prompt_holds_no_rows() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs.active().sets.push(chunk(1, 2, "rowvalue"));

    let without = asked_prompt(&mut app, &ai_sent, false);
    assert!(!without.contains("rowvalue"), "the prompt holds {without}");
    assert!(!without.contains("## Result"), "the prompt holds {without}");

    let with = asked_prompt(&mut app, &ai_sent, true);
    assert!(with.contains("rowvalue"), "the prompt holds {with}");
}

// Explain and Fix error work from what the user selected and what the server said last: a prompt
// without them answers about the whole buffer and the wrong problem.
#[test]
fn the_selection_and_the_last_error_travel_with_the_request() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs
        .active()
        .editor
        .set_text("SELECT * FROM dbo.Orders WHERE".to_owned());
    app.editor_selection = Some("FROM dbo.Orders WHERE".to_owned());
    app.session.status = Status::Failed("Incorrect syntax near 'WHERE'.".to_owned());

    let prompt = asked_prompt(&mut app, &ai_sent, false);
    assert!(
        prompt.contains("```sql\nFROM dbo.Orders WHERE\n```"),
        "the prompt holds {prompt}"
    );
    assert!(
        prompt.contains("Incorrect syntax near 'WHERE'."),
        "the prompt holds {prompt}"
    );
}

// the panel follows the request the app just started: chunks of the request it replaced would
// otherwise read as the answer to the new one, and without an id at all no answer shows up.
#[test]
fn the_panel_follows_the_answer_of_the_request_the_app_started() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs.active().editor.set_text("SELECT 1".to_owned());
    app.apply_ai_action(AiAction::Request {
        task: Task::Explain,
        include_rows: false,
        provider_id: provider_id(&app, "here"),
    });
    let (request_id, _) = sent_request(&ai_sent);

    ai_events
        .send(AiEvent::Chunk {
            request_id: request_id - 1,
            text: "oud antwoord".to_owned(),
        })
        .unwrap();
    ai_events
        .send(AiEvent::Chunk {
            request_id,
            text: "nieuw antwoord".to_owned(),
        })
        .unwrap();
    app.drain_ai_events();

    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(names(&drawn, "nieuw antwoord"), "{drawn:?}");
    assert!(
        !names(&drawn, "oud antwoord"),
        "the answer of a replaced request joins this one"
    );
}

// an inserted block goes where the cursor stood: at the end of the buffer it lands away from the
// statement being written, over it it takes the statement away.
#[test]
fn an_inserted_block_lands_where_the_cursor_stood() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    app.tabs
        .active()
        .editor
        .set_text("SELECT  FROM t".to_owned());
    app.insert_at = 7;

    app.apply_ai_action(AiAction::Insert("id".to_owned()));

    assert_eq!(app.tabs.active().editor.text, "SELECT id FROM t");
}

// a block the panel offers runs like any other script: a run that went past the gate would write
// through a database whose writes are confirmed, and one that left the buffer alone hides what
// really ran.
#[test]
fn a_block_run_replaces_the_buffer_and_goes_through_the_gate() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    app.confirm_writes.insert("reporting".to_owned(), true);

    app.apply_ai_action(AiAction::Run("DELETE FROM dbo.Orders".to_owned()));

    assert_eq!(
        app.tabs.active().editor.text,
        "DELETE FROM dbo.Orders",
        "the buffer shows what ran"
    );
    assert!(
        no_run_sent(&sent),
        "a write the gate wants confirmed went to the server anyway"
    );
    assert!(app.confirm.is_some(), "the gate asked nothing of the user");
}

// the settings window is reached from the connection bar and starts from what the store holds:
// without the button no AI command can be configured, from an empty list a saved one is edited
// as a new one.
#[test]
fn the_settings_button_in_the_bar_opens_the_window_with_the_stored_providers() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    let ctx = egui::Context::default();

    let button = text_center(&ctx, |ui| app.show_connection(ui), SETTINGS);
    frame_of(
        |ui| {
            app.show_connection(ui);
            app.show_settings(ui);
        },
        &ctx,
        click_in(button),
    );
    let drawn = frame_of(
        |ui| {
            app.show_connection(ui);
            app.show_settings(ui);
        },
        &ctx,
        Vec::new(),
    );
    assert!(names(&drawn, "here"), "the window holds {drawn:?}");
}

// a provider saved through the settings window has to reach the panel's list too: a list the panel
// never re-reads leaves the new command unusable until the app restarts.
#[test]
fn a_saved_provider_lands_in_the_store_and_the_panel() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");

    app.apply_settings_action(SettingsAction::Save(provider("here", "qwen", true)));

    assert_eq!(store(&app).ai_providers().expect("the providers").len(), 1);
    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(names(&drawn, "here"), "{drawn:?}");
}

// the AI thread is asked to stop when the window closes: a provider command still running would
// outlive the app that started it.
#[test]
fn the_ai_thread_is_shut_down_on_exit() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);

    eframe::App::on_exit(&mut app, None);

    assert!(
        matches!(ai_sent.try_recv(), Ok(AiCommand::Shutdown)),
        "the AI thread was not asked to stop"
    );
}
