use super::*;

/// The Elasticsearch profile a test connects: no user, so its password is an API key.
pub(super) fn es_profile(id: i64, read_only: bool) -> Profile {
    Profile {
        id: Some(id),
        folder: String::new(),
        name: "search".to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        cfg: ConnConfig {
            host: "example.test".to_owned(),
            port: 9200,
            database: Some("orders".to_owned()),
            user: String::new(),
            password: String::new(),
            trust_cert: false,
            encrypt: true,
            read_only,
            auth: Auth::Password,
        },
        kind: Kind::Elastic,
        color: None,
    }
}

/// The database an Elasticsearch connection names itself by: the base URL and the default index.
fn es_key() -> DbKey {
    DbKey {
        server_name: "https://example.test:9200".to_owned(),
        database: "orders".to_owned(),
    }
}

/// Opens an Elasticsearch connection for `profile` on a fake thread of its own and lets it report
/// its cluster and its default index; returns that thread's ends, with the `Connect` already spent.
pub(super) fn open_es(app: &mut App, workers: &EsWorkers, profile: Profile) -> EsEnds {
    save_profile(app, &profile);
    app.connect(profile);
    let (sent, events, cancel) = workers
        .last()
        .expect("the Elasticsearch thread of the new connection");
    sent.try_iter().for_each(drop);
    events
        .send(Event::Connected {
            server: "Elasticsearch 8.15.0".to_owned(),
        })
        .expect("the connected answer");
    events
        .send(Event::ContextChanged(es_key()))
        .expect("the context answer");
    app.drain_events();
    (sent, events, cancel)
}

/// The `Execute` the app sent to its Elasticsearch thread: its script and whether it may write.
fn sent_es_execute(sent: &Receiver<EsCommand>) -> Option<(String, bool)> {
    sent.try_iter().find_map(|command| match command {
        EsCommand::Execute {
            script,
            allow_write,
            ..
        } => Some((script, allow_write)),
        _ => None,
    })
}

// An Elasticsearch profile connected on the SQL or Redis thread never connects, and one whose
// password does not reach the thread as an API key is refused by a secured cluster.
#[test]
fn an_es_profile_opens_on_an_es_thread_with_its_settings() {
    let (mut app, workers) = app_on_es_workers();
    seed_password(31, "secret");
    let profile = es_profile(31, true);
    save_profile(&mut app, &profile);
    app.connect(profile);

    let (sent, _events, _cancel) = workers
        .last()
        .expect("an Elasticsearch thread for the Elasticsearch profile");
    let Ok(EsCommand::Connect(cfg)) = sent.try_recv() else {
        panic!("an Elasticsearch connection starts with Connect");
    };
    assert_eq!(cfg.base_url, "https://example.test:9200");
    assert_eq!(cfg.auth.as_deref(), Some("ApiKey secret"));
    assert_eq!(cfg.default_index, "orders");
    assert!(cfg.read_only);
}

// A profile without authentication must connect on a system whose keychain cannot be read: any read
// of it ends in the password prompt and the profile never connects. A password typed earlier this
// session must not reach a server that wants none either.
#[test]
fn an_es_profile_without_auth_connects_without_touching_the_keychain() {
    let (mut app, workers) = app_on_es_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(3207);
    seed_password(3207, "stale");
    let profile = Profile {
        cfg: ConnConfig {
            auth: Auth::None,
            ..es_profile(3207, true).cfg
        },
        ..es_profile(3207, true)
    };
    save_profile(&mut app, &profile);
    app.session_passwords.insert(3207, "typed".to_owned());
    app.connect(profile);

    assert!(app.password_prompt.is_none(), "nothing is asked");
    assert!(app.profile_error.is_none(), "no keychain error is shown");
    let (sent, _events, _cancel) = workers.last().expect("the profile connects");
    let Ok(EsCommand::Connect(cfg)) = sent.try_recv() else {
        panic!("an Elasticsearch connection starts with Connect");
    };
    assert_eq!(cfg.auth, None, "no Authorization header");
}

// A console request sent to another thread runs nothing, and one filed under a SQL key is a run the
// user never finds back in the log of this cluster. A read on a read-only connection must not be
// classified by the SQL gate, which refuses `GET` as a statement.
#[test]
fn an_es_read_goes_to_the_es_thread_and_into_the_log() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));

    app.run("GET /orders/_search".to_owned());

    assert_eq!(
        sent_es_execute(&sent),
        Some(("GET /orders/_search".to_owned(), false))
    );
    let entries = store(&app)
        .history(&es_key(), "", 10)
        .expect("the query log");
    assert!(
        entries
            .iter()
            .any(|entry| entry.sql == "GET /orders/_search"),
        "the request is logged under the cluster's key: {entries:?}"
    );
}

// A write sent unasked over a read-only connection deletes data the user meant to protect; only the
// answered override question may send it, with `allow_write`.
#[test]
fn an_es_write_on_a_read_only_connection_asks_before_the_override() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    link_mut(&mut app).override_on = true;

    app.run("DELETE /orders".to_owned());

    assert_eq!(sent_es_execute(&sent), None, "the question is asked first");
    let question = app.confirm.as_ref().expect("the override question");
    assert_eq!(question.dialog.kind(), ConfirmKind::Override);
    assert_eq!(question.dialog.sql(), "DELETE /orders");

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));
    assert_eq!(
        sent_es_execute(&sent),
        Some(("DELETE /orders".to_owned(), true))
    );
}

// Disconnect and cancel routed to another engine's handle are dropped: the cluster stays connected
// and the request keeps running while the window says both stopped.
#[test]
fn disconnect_and_cancel_reach_the_es_thread() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, _events, cancel) = open_es(&mut app, &workers, es_profile(31, true));

    app.run("GET /orders/_search".to_owned());
    app.request_cancel();
    assert!(
        cancel.load(Ordering::Relaxed),
        "the request is asked to stop"
    );

    app.disconnect_link(31);
    assert!(
        sent.try_iter()
            .any(|command| matches!(command, EsCommand::Disconnect)),
        "the Elasticsearch thread is asked to hang up"
    );
    assert!(app.link_index(31).is_none(), "the link is gone");
}

/// Draws one frame so the index tree asks for its listing, answers it with a single index `name`,
/// and lets the app take the answer; returns the listing's request id.
pub(super) fn answer_listing(
    app: &mut App,
    sent: &Receiver<EsCommand>,
    events: &Sender<Event>,
    name: &str,
) {
    frame(app, &egui::Context::default(), Vec::new());
    let Some(EsCommand::ListIndices { request_id }) = sent
        .try_iter()
        .find(|command| matches!(command, EsCommand::ListIndices { .. }))
    else {
        panic!("the index tree asks for the indices");
    };
    events
        .send(Event::EsListed {
            request_id,
            index: None,
            items: vec![Item {
                name: name.to_owned(),
                detail: "index".to_owned(),
            }],
        })
        .expect("the listing answer");
    app.drain_events();
}

// The tree of an Elasticsearch profile must list its own indices, and a click must open the index
// as a tab that runs its search on that connection's thread.
#[test]
fn the_index_tree_lists_indices_and_a_click_runs_the_search_of_one() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    answer_listing(&mut app, &sent, &events, "orders-2026");

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        drawn.iter().any(|shown| shown.contains("orders-2026")),
        "the index hangs under its profile: {drawn:?}"
    );

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 31,
        ask: TreeAsk::Indices(IndexTreeAction::Open("orders-2026".to_owned())),
    });
    assert_eq!(
        app.tabs.active().index(),
        Some(&crate::es::index_query::IndexQuery::new("orders-2026"))
    );
    let (script, allow_write) = sent_es_execute(&sent).expect("the search reached the thread");
    assert_eq!(
        script,
        "GET /orders-2026/_search\n{\n  \"query\": {\n    \"match_all\": {}\n  },\n  \"size\": 1000,\n  \"track_total_hits\": true\n}"
    );
    assert!(!allow_write);
}

// A tree command must reach the thread of its own link, not the connection that opened last.
#[test]
fn a_tree_command_goes_to_the_thread_of_its_own_profile() {
    let (mut app, workers) = app_on_es_workers();
    let (first, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    let (second, _events, _cancel) = open_es(&mut app, &workers, es_profile(32, true));

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 31,
        ask: TreeAsk::Indices(IndexTreeAction::Send(EsCommand::ListIndices {
            request_id: 9,
        })),
    });

    assert!(matches!(
        first.try_recv(),
        Ok(EsCommand::ListIndices { request_id: 9 })
    ));
    assert!(
        second.try_recv().is_err(),
        "the other cluster hears nothing"
    );
}

// A listing failure must reach the tree of the connection it was asked on and no other: a failed
// tree asks again, a tree still waiting does not, which tells the two trees apart.
#[test]
fn a_listing_failure_reaches_the_tree_of_its_own_connection() {
    let (mut app, workers) = app_on_es_workers();
    let (_first, _first_events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    let (_second, second_events, _cancel) = open_es(&mut app, &workers, es_profile(32, true));
    for id in [31, 32] {
        let asked = app.link_mut(id).and_then(|link| {
            link.tree
                .indices_mut()
                .and_then(|indices| indices.request())
        });
        assert!(asked.is_some(), "the tree of {id} asks for its indices");
    }

    second_events
        .send(Event::EsListFailed {
            request_id: 0,
            index: None,
            message: "boom".to_owned(),
        })
        .expect("the failure answer");
    app.drain_events();

    let again = |app: &mut App, id| {
        app.link_mut(id).and_then(|link| {
            link.tree
                .indices_mut()
                .and_then(|indices| indices.request())
        })
    };
    assert!(again(&mut app, 32).is_some(), "the failed tree asks again");
    assert!(again(&mut app, 31).is_none(), "the other tree still waits");
}

// A second click on an index must show the tab it has and search again, not add a tab or do
// nothing.
#[test]
fn a_second_click_on_an_index_reruns_its_tab() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    let click = || TreeAction::Tree {
        profile_id: 31,
        ask: TreeAsk::Indices(IndexTreeAction::Open("orders".to_owned())),
    };
    app.apply_tree_action(click());
    assert!(sent_es_execute(&sent).is_some());
    let query_id = link(&app).session.query_id;
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::ZERO,
            total_rows: 0,
        })
        .expect("the done answer");
    app.drain_events();
    let tabs = app.tabs.saved().len();

    app.apply_tree_action(click());

    assert_eq!(app.tabs.saved().len(), tabs, "the tab is reused");
    assert!(sent_es_execute(&sent).is_some(), "the search ran again");
}

// An Elasticsearch command sent to a SQL connection must fail the tab with the engine named: a
// dropped command leaves the tab on Running for good.
#[test]
fn an_es_command_sent_to_a_sql_connection_fails_the_tab() {
    let (mut app, workers) = app_on_workers(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    );
    let (sent, _events) = open_connection(
        &mut app,
        &workers,
        profile(Some(7), "", "example", Environment::Test, false),
    );
    connected_query(&mut app, "SELECT 1");
    sent.try_iter().for_each(drop);

    app.send_es(7, EsCommand::ListIndices { request_id: 1 });

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("Elasticsearch commands is not available on SQL Server".to_owned())
    );
    assert!(sent.try_recv().is_err(), "nothing reached the SQL thread");
}

// A command for an Elasticsearch thread that has stopped must end the query the tab was running,
// not leave it running for good.
#[test]
fn an_es_command_for_a_stopped_thread_fails_the_tab() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    app.run("GET /orders/_search".to_owned());
    drop(sent);

    app.send_es(31, EsCommand::ListIndices { request_id: 1 });

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("the connection thread stopped".to_owned())
    );
}

// A new connection starts a new tree: indices of the cluster it replaced would be offered as if
// they were the new cluster's.
#[test]
fn a_new_connection_resets_the_index_tree() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    answer_listing(&mut app, &sent, &events, "orders-2026");

    events
        .send(Event::Connected {
            server: "Elasticsearch 8.15.0".to_owned(),
        })
        .expect("the connected answer");
    app.drain_events();
    frame(&mut app, &egui::Context::default(), Vec::new());

    assert!(
        sent.try_iter()
            .any(|command| matches!(command, EsCommand::ListIndices { .. })),
        "the tree asks for its indices again"
    );
}

// A picker on an engine without databases opens an empty list; the default index is only a name,
// in weak text.
#[test]
fn the_es_bar_names_the_default_index_without_a_database_picker() {
    let (mut app, workers) = app_on_es_workers();
    open_es(&mut app, &workers, es_profile(31, false));

    let ctx = egui::Context::default();
    let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_connection(ui));
    let weak = ctx.global_style().visuals.weak_text_color();
    let index_is_weak = output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Text(text)
            if text.galley.text() == "orders"
                && text.galley.job.sections.iter().all(|s| s.format.color == weak))
    });
    output.drop_without_applying_deltas();
    assert!(index_is_weak, "the default index is weak text");
    let index = text_center(&ctx, |ui| app.show_connection(ui), "orders");
    frame_of(|ui| app.show_connection(ui), &ctx, click_in(index));
    let drawn = frame_of(|ui| app.show_connection(ui), &ctx, Vec::new());

    assert!(
        !drawn.iter().any(|shown| shown == "other"),
        "no picker opens: {drawn:?}"
    );
}

// The Profile toggle changes what is sent, never what the user typed: the editor text and the log keep the
// request as written, and only an Elasticsearch connection offers the toggle.
#[test]
fn the_profile_toggle_profiles_the_sent_search_and_leaves_the_editor_text() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    app.tabs.active().editor.text = "GET /orders/_search".to_owned();
    let drawn = texts(|ui| app.show_editor_bar(ui));
    assert!(drawn.iter().any(|shown| shown == "Profile"), "{drawn:?}");

    app.profile_search = true;
    app.run("GET /orders/_search".to_owned());

    let (script, _) = sent_es_execute(&sent).expect("the search reached the thread");
    let requests = crate::es::console::parse_console(&script).expect("a console script");
    assert_eq!(requests[0].body.as_deref(), Some("{\"profile\":true}"));
    assert_eq!(app.tabs.active().editor.text, "GET /orders/_search");
    let entries = store(&app)
        .history(&es_key(), "", 10)
        .expect("the query log");
    assert!(
        entries
            .iter()
            .any(|entry| entry.sql == "GET /orders/_search")
    );
}

// The toggle is per run, not per script text: off, the search goes out as typed; on, a connection that
// is not Elasticsearch must not get its SQL rewritten and shows no Profile checkbox.
#[test]
fn the_profile_toggle_is_off_by_default_and_only_for_elasticsearch() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    app.run("GET /orders/_search".to_owned());
    let (script, _) = sent_es_execute(&sent).expect("the search reached the thread");
    assert_eq!(script, "GET /orders/_search");

    let (mut sql_app, sql_sent, _events) = app_on_test_channels();
    link_mut(&mut sql_app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    sql_app.profile_search = true;
    let drawn = texts(|ui| sql_app.show_editor_bar(ui));
    assert!(!drawn.iter().any(|shown| shown == "Profile"), "{drawn:?}");
    sql_app.run("SELECT 1".to_owned());
    let Ok(Command::Execute { sql, .. }) = sql_sent.try_recv() else {
        panic!("the SQL run goes out");
    };
    assert_eq!(sql, "SELECT 1");
}
