use super::*;

/// A provider as the settings window saves it: `name`, starting `program`, flagged `local`.
fn provider(name: &str, program: &str, local: bool) -> AiProvider {
    AiProvider {
        id: None,
        name: name.to_owned(),
        program: program.to_owned(),
        args: vec!["-p".to_owned()],
        local,
        share_server: local,
        share_error: local,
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

/// Asks the provider named `name` to explain the buffer of the tab on screen.
fn ask(app: &App, name: &str) -> AiAction {
    AiAction::Request {
        task: Task::Explain,
        include_rows: false,
        provider_id: provider_id(app, name),
    }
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

/// Asks for the buffer to be explained and hands back the prompt that went with it.
fn asked_prompt(app: &mut App, sent: &Receiver<AiCommand>, include_rows: bool) -> String {
    let provider_id = provider_id(app, "here");
    app.apply_ai_action(AiAction::Request {
        task: Task::Explain,
        include_rows,
        provider_id,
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
    link_mut(app).profile.ai_local_only = true;
    for profile in &mut app.profiles {
        profile.ai_local_only = profile.id == Some(STORED_PROFILE);
    }
}

/// Gives the buffer of the tab on screen a selection by dragging the pointer over it: press past
/// its last character and release where `from` starts, which is a drag the cursor comes back on —
/// its anchor ends up behind its end. The buffer is drawn first, because the editor forgets a
/// cursor that describes another buffer.
fn select_in_editor(app: &mut App, ctx: &egui::Context, buffer: &str, from: usize) {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.show_editor(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    let text = drawn
        .iter()
        .find(|clipped| match &clipped.shape {
            egui::Shape::Text(galley) => galley.galley.text() == buffer,
            _ => false,
        })
        .expect("the buffer is drawn")
        .shape
        .visual_bounding_rect();
    let char_width = text.width() / buffer.chars().count() as f32;
    let high = text.center().y;
    let press = egui::pos2(text.max.x + char_width, high);
    let release = egui::pos2(text.min.x + char_width * (from as f32 + 0.5), high);
    frame_of(
        |ui| {
            app.show_editor(ui);
        },
        ctx,
        vec![
            egui::Event::PointerMoved(press),
            egui::Event::PointerButton {
                pos: press,
                pressed: true,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame_of(
        |ui| {
            app.show_editor(ui);
        },
        ctx,
        vec![egui::Event::PointerMoved(release)],
    );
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

// the rule belongs to the tab's profile, not to the open link: with the link gone the tab keeps its
// rows, and a rule read from the link would list the cloud providers and let them take those rows.
#[test]
fn a_local_only_profile_stays_local_only_after_the_connection_closed() {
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
    let cloud = ask(&app, "cloud");

    app.close_link(STORED_PROFILE);

    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(
        !names(&drawn, "cloud"),
        "a provider that leaves the machine is offered: {drawn:?}"
    );
    app.apply_ai_action(cloud);
    assert!(
        ai_sent.try_recv().is_err(),
        "a cloud provider is asked for the rows of a closed local-only connection"
    );
}

// a profile deleted while its tab stays open is unknown, and unknown fails closed: reading it as
// "no rule" would send the rows of a possibly protected profile to a cloud provider.
#[test]
fn a_tab_whose_profile_was_deleted_counts_as_local_only() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_as(&mut app, Environment::Test, false, "reporting");
    seed_providers(
        &mut app,
        &[
            provider("here", "qwen", true),
            provider("cloud", "claude", false),
        ],
    );
    let cloud = ask(&app, "cloud");

    app.delete(STORED_PROFILE);

    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(
        !names(&drawn, "cloud"),
        "a provider that leaves the machine is offered: {drawn:?}"
    );
    app.apply_ai_action(cloud);
    assert!(
        ai_sent.try_recv().is_err(),
        "a cloud provider is asked for a tab whose profile is gone"
    );
}

// closing the connection is not the rule: a profile without it keeps its cloud providers after the
// disconnect, and a tab that belongs to no profile at all is read as local-only.
#[test]
fn only_the_profile_decides_what_a_closed_or_unbound_tab_may_ask() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Test, false, "reporting");
    seed_providers(
        &mut app,
        &[
            provider("here", "qwen", true),
            provider("cloud", "claude", false),
        ],
    );

    app.close_link(STORED_PROFILE);
    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(
        names(&drawn, "cloud"),
        "a closed connection of a free profile loses its providers: {drawn:?}"
    );

    app.tabs.active().profile_id = None;
    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(
        !names(&drawn, "cloud"),
        "a tab without a profile is offered a cloud provider: {drawn:?}"
    );
}

// the filter follows the profile, not the `local` flag alone: filtering on the flag hides every
// provider that does not run here from a profile that allows them.
#[test]
fn a_profile_without_the_rule_lists_the_provider_that_leaves_the_machine() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Test, false, "reporting");
    seed_providers(
        &mut app,
        &[
            provider("here", "qwen", true),
            provider("cloud", "claude", false),
        ],
    );

    let drawn = ai_frame(&mut app, &egui::Context::default());
    assert!(
        names(&drawn, "cloud"),
        "the combo holds {drawn:?} for a profile that allows both"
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

    app.apply_ai_action(ask(&app, "cloud"));

    assert!(
        ai_sent.try_recv().is_err(),
        "the AI thread is started for nothing"
    );
    assert!(
        names(&texts(|ui| app.show_status(ui)), LOCAL_ONLY),
        "the refusal is not said"
    );
}

// the rule is the profile and the flag together: a check on the flag alone refuses a cloud
// provider on every profile, a check on the profile alone refuses the command that runs here.
#[test]
fn the_local_only_rule_refuses_nothing_else() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    seed_providers(
        &mut app,
        &[
            provider("here", "qwen", true),
            provider("cloud", "claude", false),
        ],
    );

    connect_local_only(&mut app);
    app.apply_ai_action(ask(&app, "here"));
    assert!(
        matches!(ai_sent.try_recv(), Ok(AiCommand::Run { .. })),
        "the command that runs here is refused on a local-only profile"
    );

    connect_as(&mut app, Environment::Test, false, "reporting");
    for profile in &mut app.profiles {
        profile.ai_local_only = false;
    }
    app.apply_ai_action(ask(&app, "cloud"));
    assert!(
        matches!(ai_sent.try_recv(), Ok(AiCommand::Run { .. })),
        "a cloud provider is refused on a profile without the rule"
    );
}

// a provider deleted in the settings window can still be the one the panel holds: a request for it
// must not start anything, and has to say why nothing happens.
#[test]
fn a_request_for_a_provider_that_is_gone_is_refused() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);

    app.apply_ai_action(AiAction::Request {
        task: Task::Explain,
        include_rows: false,
        provider_id: 999,
    });

    assert!(ai_sent.try_recv().is_err(), "a request went out anyway");
    assert!(
        names(&texts(|ui| app.show_status(ui)), PROVIDER_GONE),
        "the refusal is not said"
    );
}

// a request the AI thread cannot take is said in the status line, and the panel does not start
// following it: a panel following a request that never answers has no way out but Cancel.
#[test]
fn a_request_the_ai_thread_cannot_take_is_said() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    drop(ai_sent);

    app.apply_ai_action(ask(&app, "here"));
    ai_events
        .send(AiEvent::Chunk {
            request_id: 1,
            text: "antwoord".to_owned(),
        })
        .unwrap();
    app.drain_ai_events();

    assert!(
        names(&texts(|ui| app.show_status(ui)), AI_THREAD_STOPPED),
        "the dead thread is not said"
    );
    assert!(
        !names(&ai_frame(&mut app, &egui::Context::default()), "antwoord"),
        "the panel follows a request the thread never took"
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
    app.tabs
        .active()
        .sets
        .push(Arc::new(chunk(1, 2, "rowvalue")));

    let without = asked_prompt(&mut app, &ai_sent, false);
    assert!(!without.contains("rowvalue"), "the prompt holds {without}");
    assert!(!without.contains("## Result"), "the prompt holds {without}");

    let with = asked_prompt(&mut app, &ai_sent, true);
    assert!(with.contains("rowvalue"), "the prompt holds {with}");
}

// the context holds the first result set of the tab, not the last: the question is about the query
// on screen, and a second set can be anything the user ran below it.
#[test]
fn the_prompt_holds_the_first_result_set_of_the_tab() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs
        .active()
        .sets
        .push(Arc::new(chunk(1, 1, "firstvalue")));
    app.tabs
        .active()
        .sets
        .push(Arc::new(chunk(1, 1, "secondvalue")));

    let prompt = asked_prompt(&mut app, &ai_sent, true);
    assert!(prompt.contains("firstvalue"), "the prompt holds {prompt}");
    assert!(!prompt.contains("secondvalue"), "the prompt holds {prompt}");
}

// the selection that reaches the prompt is cut at character indices and in the order the cursor
// came back from: byte offsets cut the wrong text after an é, an unordered range cuts nothing at
// all or cuts the buffer in half.
#[test]
fn the_selection_of_the_buffer_travels_with_the_request() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    let buffer = "SELECT 'éé' FROM dbo.Orders";
    app.tabs.active().editor.set_text(buffer.to_owned());
    select_in_editor(&mut app, &egui::Context::default(), buffer, 12);

    let prompt = asked_prompt(&mut app, &ai_sent, false);
    assert!(
        prompt.contains("```sql\nFROM dbo.Orders\n```"),
        "the prompt holds {prompt}"
    );
}

// a provider that leaves the machine gets neither the server name nor the error text unless the
// user ticked them: both identify the client's infrastructure.
#[test]
fn a_non_local_provider_prompt_carries_no_server_name_or_error_text_by_default() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("cloud", "claude", false)]);
    app.tabs.active().editor.set_text("SELCT 1".to_owned());
    app.tabs.active().status = Status::Failed("Incorrect syntax near 'SELCT'.".to_owned());

    app.apply_ai_action(ask(&app, "cloud"));
    let prompt = sent_request(&ai_sent).1;

    assert!(
        !prompt.contains("example.test"),
        "the prompt holds {prompt}"
    );
    assert!(
        !prompt.contains("Incorrect syntax near 'SELCT'."),
        "the prompt holds {prompt}"
    );
    assert!(
        prompt.contains("- database: reporting"),
        "the prompt holds {prompt}"
    );
}

// each sharing flag opens exactly its own item: a swapped or hard-coded flag would leak the error
// text when only the server name was allowed, or the reverse.
#[test]
fn each_sharing_flag_adds_only_its_own_item() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    let server_only = AiProvider {
        share_server: true,
        ..provider("server", "claude", false)
    };
    let error_only = AiProvider {
        share_error: true,
        ..provider("error", "claude", false)
    };
    seed_providers(&mut app, &[server_only, error_only]);
    app.tabs.active().editor.set_text("SELCT 1".to_owned());
    app.tabs.active().status = Status::Failed("Incorrect syntax near 'SELCT'.".to_owned());

    app.apply_ai_action(ask(&app, "server"));
    let prompt = sent_request(&ai_sent).1;
    assert!(prompt.contains("example.test"), "the prompt holds {prompt}");
    assert!(
        !prompt.contains("Incorrect syntax"),
        "the prompt holds {prompt}"
    );

    app.apply_ai_action(ask(&app, "error"));
    let prompt = sent_request(&ai_sent).1;
    assert!(
        !prompt.contains("example.test"),
        "the prompt holds {prompt}"
    );
    assert!(
        prompt.contains("Incorrect syntax"),
        "the prompt holds {prompt}"
    );
}

// the plan prompt follows the provider's server rule and never carries an error, whatever the
// provider is allowed: a plan prompt that ignored the rule leaks the server to a cloud model.
#[test]
fn the_plan_prompt_follows_the_server_flag_and_never_holds_the_error() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    app.tabs.active().status = Status::Failed("Incorrect syntax near 'SELCT'.".to_owned());
    let open = AiProvider {
        share_server: true,
        share_error: true,
        ..provider("open", "claude", false)
    };
    seed_providers(&mut app, &[provider("closed", "claude", false), open]);

    app.ai_providers.retain(|p| p.name == "closed");
    app.explain_plan_with_ai(&scan_plan());
    let closed = app.plan_prompt.take().expect("a prompt").text;
    assert!(
        !closed.contains("example.test"),
        "the prompt holds {closed}"
    );

    app.reload_ai_providers();
    app.ai_providers.retain(|p| p.name == "open");
    app.explain_plan_with_ai(&scan_plan());
    let text = app.plan_prompt.take().expect("a prompt").text;
    assert!(text.contains("example.test"), "the prompt holds {text}");
    assert!(
        !text.contains("Incorrect syntax"),
        "the prompt holds {text}"
    );
}

// the retention chosen in the settings window has to reach the store, or the choice is gone at the
// next start; and the start must prune with it, or the history grows for ever.
#[test]
fn the_retention_reaches_the_store_and_the_start_prunes_with_it() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.apply_settings_action(SettingsAction::HistoryRetention(7));
    assert_eq!(store(&app).history_retention_days().expect("days"), 7);

    let store = Store::open_in_memory().expect("store");
    let key = DbKey {
        server_name: "example.test".to_owned(),
        database: "reporting".to_owned(),
    };
    store.record_query(&key, "SELECT 1", 1).expect("old entry");
    store
        .record_query(&key, "SELECT 2", now_ms())
        .expect("new entry");
    let mut harness = egui_kittest::Harness::builder().build_eframe(|cc| {
        let keychain = Keychain {
            password: |_| Ok(None),
            set_password: |_, _| Ok(()),
            delete_password: |_| Ok(()),
        };
        App::with_env(&cc.egui_ctx, store, keychain)
    });
    harness.run_steps(1);
    let kept = harness
        .state_mut()
        .store
        .as_ref()
        .expect("store")
        .history(&key, "", 10);
    let kept: Vec<String> = kept.expect("history").into_iter().map(|e| e.sql).collect();
    assert_eq!(kept, ["SELECT 2"]);
    assert_eq!(
        harness.state_mut().settings.history_retention_days,
        90,
        "the window starts from the stored retention"
    );
}

// a snippet written in the settings window has to reach the store, and the start has to load it back
// into the window and the editors, or the snippet is gone after a restart.
#[test]
fn a_saved_snippet_is_written_and_loaded_at_the_next_start() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let snippet = crate::store::settings::Snippet {
        engine: crate::engine::Kind::Mssql,
        abbreviation: "mine".to_owned(),
        template: "SELECT $0".to_owned(),
    };
    app.apply_settings_action(SettingsAction::Snippets(vec![snippet.clone()]));
    assert_eq!(
        store(&app).snippets().expect("snippets"),
        std::slice::from_ref(&snippet)
    );

    let restarted = Store::open_in_memory().expect("store");
    restarted
        .set_snippets(std::slice::from_ref(&snippet))
        .expect("write");
    let mut harness = egui_kittest::Harness::builder().build_eframe(|cc| {
        let keychain = Keychain {
            password: |_| Ok(None),
            set_password: |_, _| Ok(()),
            delete_password: |_| Ok(()),
        };
        App::with_env(&cc.egui_ctx, restarted, keychain)
    });
    harness.run_steps(1);
    assert_eq!(*harness.state_mut().settings.snippets(), vec![snippet]);
}

// the error a request is told about belongs to the tab on screen: the last query of the session can
// be another tab's, and pairing this buffer with that error sends `Fix error` at the wrong script.
#[test]
fn the_error_of_the_prompt_is_the_error_of_the_tab_on_screen() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_to(&mut app, "example.test", "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs.active().editor.set_text("SELCT 1".to_owned());
    app.tabs.active().status = Status::Failed("Incorrect syntax near 'SELCT'.".to_owned());
    app.tabs.add();
    app.tabs.active().editor.set_text("SELECT 2".to_owned());

    let clean = asked_prompt(&mut app, &ai_sent, false);
    assert!(
        !clean.contains("Incorrect syntax near 'SELCT'."),
        "the prompt holds {clean}"
    );
    assert!(!clean.contains("## Last error"), "the prompt holds {clean}");

    app.tabs.select(0);
    let failed = asked_prompt(&mut app, &ai_sent, false);
    assert!(
        failed.contains("Incorrect syntax near 'SELCT'."),
        "the prompt holds {failed}"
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
    app.apply_ai_action(ask(&app, "here"));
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
// statement being written, over it it takes that statement away.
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

// Replace puts the block in the buffer in place of what is there: inserted it leaves the old
// statement standing, dropped it leaves the question unanswered.
#[test]
fn a_replaced_block_takes_the_buffer() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.apply_ai_action(AiAction::Replace("SELECT 2".to_owned()));

    assert_eq!(app.tabs.active().editor.text, "SELECT 2");
}

// a block the panel offers runs like any other script: a run that went past the gate would write
// through a database whose writes are confirmed, and one that left the buffer alone hides what
// really ran.
#[test]
fn a_block_run_replaces_the_buffer_and_goes_through_the_gate() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    link_mut(&mut app)
        .confirm_writes
        .insert("reporting".to_owned(), true);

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
// without the button no AI command can be configured, and from an empty list a saved one is
// edited as a new one.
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

/// A plan of `SELECT … WHERE email = 'jan@example.test'` with one scan.
fn scan_plan() -> crate::model::plan::Plan {
    crate::model::plan::Plan {
        statement: "SELECT id FROM dbo.orders WHERE email = 'jan@example.test'".to_owned(),
        total_cost: 1.0,
        roots: vec![crate::model::plan::PlanNode {
            physical_op: "Table Scan".to_owned(),
            logical_op: "Table Scan".to_owned(),
            object: Some("[dbo].[orders]".to_owned()),
            estimated_rows: 5.0,
            actual_rows: None,
            subtree_cost: 1.0,
            own_cost: 1.0,
            warnings: Vec::new(),
            children: Vec::new(),
        }],
        missing_indexes: Vec::new(),
        properties: Default::default(),
    }
}

// the plan button is one more door to a provider: on a local-only profile it must pick a command
// that runs here even when the default one leaves the machine.
#[test]
fn explaining_a_plan_on_a_local_only_profile_goes_to_the_local_provider() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_local_only(&mut app);
    let mut cloud = provider("cloud", "claude", false);
    cloud.is_default = true;
    seed_providers(&mut app, &[cloud, provider("here", "qwen", true)]);

    app.explain_plan_with_ai(&scan_plan());
    app.send_plan_prompt();

    match ai_sent.try_recv() {
        Ok(AiCommand::Run { provider, .. }) => assert!(provider.local, "{}", provider.name),
        _ => panic!("the plan went nowhere"),
    }
}

// with only remote providers a local-only profile has nobody to ask: nothing is prepared, sent, or
// said to a provider.
#[test]
fn explaining_a_plan_on_a_local_only_profile_without_a_local_provider_sends_nothing() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_local_only(&mut app);
    seed_providers(&mut app, &[provider("cloud", "claude", false)]);

    app.explain_plan_with_ai(&scan_plan());
    app.send_plan_prompt();

    assert!(app.plan_prompt.is_none());
    assert!(ai_sent.try_recv().is_err(), "a remote provider was called");
    assert!(names(&texts(|ui| app.show_status(ui)), LOCAL_ONLY));
}

// a prompt waits in a window the profile can change under: Send checks the rule again, or a prompt
// prepared before the profile went local-only still reaches the remote provider.
#[test]
fn a_waiting_plan_prompt_is_checked_again_when_it_is_sent() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_as(&mut app, Environment::Test, false, "reporting");
    seed_providers(&mut app, &[provider("cloud", "claude", false)]);
    app.explain_plan_with_ai(&scan_plan());
    assert!(app.plan_prompt.is_some());

    for profile in &mut app.profiles {
        profile.ai_local_only = profile.id == Some(STORED_PROFILE);
    }
    app.send_plan_prompt();

    assert!(ai_sent.try_recv().is_err(), "a remote provider was called");
}

// the user reads the prompt before it leaves: preparing sends nothing, the window shows the text,
// and Send ships exactly that text, without the editor's SQL or the plan's literals.
#[test]
fn the_plan_prompt_is_shown_before_it_is_sent_and_sent_as_shown() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let (ai_sent, _ai_events) = hold_ai(&mut app);
    connect_as(&mut app, Environment::Test, false, "reporting");
    app.tabs
        .active()
        .editor
        .set_text("SELECT hidden_in_editor".to_owned());
    seed_providers(&mut app, &[provider("here", "qwen", true)]);

    app.explain_plan_with_ai(&scan_plan());

    assert!(ai_sent.try_recv().is_err(), "sent before the user agreed");
    let drawn = texts(|ui| app.show_plan_prompt(ui.ctx()));
    assert!(
        drawn.iter().any(|shown| shown.contains("Table Scan")),
        "{drawn:?}"
    );
    let shown = app
        .plan_prompt
        .as_ref()
        .expect("a prompt waits")
        .text
        .clone();
    app.send_plan_prompt();
    let (_, prompt) = sent_request(&ai_sent);
    assert_eq!(prompt, shown);
    assert!(!prompt.contains("hidden_in_editor"), "{prompt}");
    assert!(!prompt.contains("jan@example.test"), "{prompt}");
}

// the button is the only way to the plan prompt: a button that is not drawn or not wired leaves the
// feature unreachable.
#[test]
fn the_button_under_a_plan_opens_its_prompt() {
    use super::super::plan_ai::EXPLAIN_WITH_AI;
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Test, false, "reporting");
    seed_providers(&mut app, &[provider("here", "qwen", true)]);
    app.tabs.active().plans.push(scan_plan());
    app.tab = ResultsTab::Plan;
    let ctx = egui::Context::default();

    let at = text_center(&ctx, |ui| app.show_results(ui), EXPLAIN_WITH_AI);
    frame_of(|ui| app.show_results(ui), &ctx, click_in(at));

    assert!(app.plan_prompt.is_some(), "the click prepared no prompt");
}
