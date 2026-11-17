use super::*;

/// Sixty tables of one schema: enough that the last of them sits below the fold of the panel and
/// reaching it is a scroll and not a glance.
fn tables(count: usize) -> Vec<String> {
    (0..count).map(|at| format!("t{at:03}")).collect()
}

/// Alt+Enter: the palette's "show it in the tree".
fn alt_enter() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::ALT,
    }
}

/// One frame of the panels with the quick search over them: the tree and the palette answer the same
/// keys, which is how the app draws them.
fn panels_and_search(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
    let output = ctx.run_ui(window_input(events), |ui| {
        app.show_panels(ui);
        app.show_search(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    text_of(&drawn)
}

/// The rectangles one frame of the panels paints, in the context the test's frames share.
fn panel_rects(app: &mut App, ctx: &egui::Context) -> Vec<egui::epaint::RectShape> {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_panels(ui));
    let rects = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        })
        .collect();
    output.drop_without_applying_deltas();
    rects
}

/// Whether any text of the frame contains `needle`: the palette names its rows `schema.name`, the
/// tree of the grouped view names them bare, so one of them tells the two apart.
fn shown(drawn: &[String], needle: &str) -> bool {
    drawn.iter().any(|text| text.contains(needle))
}

/// Colours within a rounding step of each other: the light of a reveal fades with the clock, so the
/// shade it paints depends on the milliseconds the frames of a test take.
fn near(got: egui::Color32, want: egui::Color32) -> bool {
    [
        (got.r(), want.r()),
        (got.g(), want.g()),
        (got.b(), want.b()),
    ]
    .into_iter()
    .all(|(got, want)| (got as i16 - want as i16).abs() <= 2)
}

// a lost connection reopens inside the next run, which says `Connected` ahead of its rows: a UI that
// ended the running tab on it loses the rows, and one that kept its tree lists what the dropped
// session had loaded.
#[test]
fn a_connection_reopened_inside_a_run_reloads_the_tree_and_keeps_the_run() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, false),
        "master",
    );
    sent.try_iter().for_each(drop);
    app.run("SELECT 1".to_owned());
    let query_id = sent
        .try_iter()
        .find_map(|command| match command {
            Command::Execute { query_id, .. } => Some(query_id),
            _ => None,
        })
        .expect("the run goes out");

    for event in [
        Event::Connected {
            server: SERVER.to_owned(),
        },
        Event::ContextChanged(test_key("master")),
        Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        },
        Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 1, "1"),
        },
        Event::QueryDone {
            query_id,
            elapsed: Duration::ZERO,
            total_rows: 1,
        },
    ] {
        events.send(event).unwrap();
    }
    app.drain_events();

    assert!(
        sent.try_iter().any(|command| matches!(
            command,
            Command::Explore {
                node: Node::Databases,
                ..
            }
        )),
        "the tree asks the reopened connection for its databases"
    );
    let done = Status::Done {
        rows: 1,
        elapsed: Duration::ZERO,
    };
    assert_eq!(link(&app).session.status, done);
    assert_eq!(app.tabs.active().status, done, "the tab keeps its run");
}

// a query asked for on a profile that is not open has to run on that profile: a tab bound to no
// connection, or to the one that was on screen, puts its rows somewhere else.
#[test]
fn a_new_query_opens_a_tab_on_the_profile_it_was_asked_for() {
    let (mut app, workers) = app_on_test_workers();
    save_profile(
        &mut app,
        &profile(Some(80), "clients", "shop", Environment::Test, false),
    );

    app.apply_tree_action(TreeAction::NewQuery(80));

    assert_eq!(
        app.tabs.active().profile_id,
        Some(80),
        "the tab on screen belongs to that profile"
    );
    let (sent, _events) = workers.last().expect("a worker of its own");
    assert!(
        matches!(sent.try_iter().next(), Some(Command::Connect(_))),
        "the profile is connected before the tab runs anything"
    );
    assert_eq!(
        app.tabs.active().profile_id,
        Some(80),
        "connecting leaves the tab that was asked for on screen"
    );
}

// a new query on a profile that is already open joins it with a tab of its own: reusing the tab on
// screen throws away the buffer the user was typing.
#[test]
fn a_new_query_on_an_open_profile_adds_a_tab_and_reuses_its_link() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent, _events) = connect(
        &mut app,
        &workers,
        profile(Some(81), "", "shop", Environment::Test, false),
        "shop",
    );
    let before = app.tabs.saved().len();

    app.apply_tree_action(TreeAction::NewQuery(81));

    assert_eq!(app.tabs.saved().len(), before + 1, "a tab of its own");
    assert_eq!(app.links.len(), 1, "and no second connection");
    assert_eq!(app.tabs.active().profile_id, Some(81));
}

/// The text the profile form draws, after its frames have settled.
fn form_shown(app: &mut App) -> Vec<String> {
    let ctx = egui::Context::default();
    for _ in 0..3 {
        frame_of(|ui| app.show_profile_form(ui.ctx()), &ctx, Vec::new());
    }
    texts(|ui| app.show_profile_form(ui.ctx()))
}

// an Edit that opens the form of another profile, a New that drops the folder its button was
// clicked in, or a Duplicate that copies nothing, has the user retype a connection the tree holds.
#[test]
fn the_form_holds_the_profile_the_tree_opened_it_for() {
    let (mut app, _sent, _events) = app_on_test_channels();
    save_profile(
        &mut app,
        &profile(Some(82), "clients", "shop", Environment::Test, false),
    );

    app.apply_tree_action(TreeAction::New {
        folder: "clients".to_owned(),
    });
    let shown = form_shown(&mut app);
    assert!(
        names(&shown, "clients"),
        "the folder the button was clicked in: {shown:?}"
    );
    assert!(
        names(&shown, "New connection"),
        "a profile that is not saved yet: {shown:?}"
    );
    assert!(
        !names(&shown, "shop"),
        "a New starts without the name of another profile: {shown:?}"
    );

    app.apply_tree_action(TreeAction::Edit(82));
    let shown = form_shown(&mut app);
    assert!(
        names(&shown, "shop"),
        "the profile that is edited: {shown:?}"
    );
    assert!(names(&shown, "clients"), "in its folder: {shown:?}");
    assert!(
        names(&shown, "Edit connection"),
        "the row that is already saved: {shown:?}"
    );

    app.apply_tree_action(TreeAction::Duplicate(82));
    let shown = form_shown(&mut app);
    assert!(
        names(&shown, "shop"),
        "the copy carries the fields of its original: {shown:?}"
    );
    assert!(
        names(&shown, "New connection"),
        "and is saved as a row of its own: {shown:?}"
    );
}

// a Duplicate that keeps the id of the profile it copies writes over that profile instead of
// saving a second one beside it.
#[test]
fn a_duplicate_saves_a_row_of_its_own() {
    let (mut app, _sent, _events) = app_on_test_channels();
    save_profile(
        &mut app,
        &profile(Some(83), "clients", "shop", Environment::Test, false),
    );
    app.apply_tree_action(TreeAction::Duplicate(83));

    let ctx = egui::Context::default();
    for _ in 0..3 {
        frame_of(|ui| app.show_profile_form(ui.ctx()), &ctx, Vec::new());
    }
    let save = text_center(&ctx, |ui| app.show_profile_form(ui.ctx()), "Save");
    frame_of(|ui| app.show_profile_form(ui.ctx()), &ctx, click_in(save));

    let saved = store(&app).profiles().expect("profiles");
    let copies = saved
        .iter()
        .filter(|profile| profile.name == "shop")
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 2, "{saved:?}");
    assert_ne!(copies[0].id, copies[1].id, "the copy is a row of its own");
}

// the panel keeps the listing it draws from frame to frame: what the app reads back from the store
// has to come over into it, or the tree goes on grouping a profile the user moved to another folder
// under the folder it left.
#[test]
fn the_tree_lists_the_profiles_the_store_holds_now() {
    let (mut app, _sent, _events) = app_on_test_channels();
    save_profile(
        &mut app,
        &profile(Some(84), "clients", "shop", Environment::Test, false),
    );
    save_profile(
        &mut app,
        &profile(Some(85), "clients", "warehouse", Environment::Test, false),
    );
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        names(&drawn, &format!("{} clients", icons::FOLDER))
            && !names(&drawn, &format!("{} ops", icons::FOLDER)),
        "both profiles sit in clients: {drawn:?}"
    );

    let moved = profile(Some(85), "ops", "000 depot", Environment::Test, false);
    store(&app)
        .save_profile(&moved)
        .expect("the moved profile is saved");
    app.reload_profiles();
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        names(&drawn, &format!("{} ops", icons::FOLDER)) && names(&drawn, "000 depot"),
        "the tree lists the profile under the folder the store holds it in: {drawn:?}"
    );
}

// a Delete that removes on the button press takes a profile, its password and its connection
// without asking; one that asks and never removes leaves a connection the user closed on the list.
#[test]
fn deleting_a_profile_asks_and_then_closes_its_connection() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent, _events) = connect(
        &mut app,
        &workers,
        profile(Some(84), "", "shop", Environment::Test, false),
        "shop",
    );

    app.apply_tree_action(TreeAction::Delete(84));
    assert!(app.link(84).is_some(), "the tree only asks");
    assert!(
        store(&app)
            .profiles()
            .expect("profiles")
            .iter()
            .any(|profile| profile.id == Some(84)),
        "nothing is removed before the answer"
    );

    let ctx = egui::Context::default();
    for _ in 0..3 {
        frame_of(|ui| app.show_delete_question(ui.ctx()), &ctx, Vec::new());
    }
    let yes = text_center(&ctx, |ui| app.show_delete_question(ui.ctx()), "Yes");
    frame_of(|ui| app.show_delete_question(ui.ctx()), &ctx, click_in(yes));

    assert!(app.link(84).is_none(), "the answer closes its connection");
    assert!(
        !store(&app)
            .profiles()
            .expect("profiles")
            .iter()
            .any(|profile| profile.id == Some(84)),
        "and removes the row"
    );
}

// a No that still removes, or one that leaves the question standing, deletes the moment the user
// changes their mind about the second Yes.
#[test]
fn no_in_the_delete_question_removes_nothing() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent, _events) = connect(
        &mut app,
        &workers,
        profile(Some(85), "", "shop", Environment::Test, false),
        "shop",
    );

    app.apply_tree_action(TreeAction::Delete(85));
    let ctx = egui::Context::default();
    for _ in 0..3 {
        frame_of(|ui| app.show_delete_question(ui.ctx()), &ctx, Vec::new());
    }
    let no = text_center(&ctx, |ui| app.show_delete_question(ui.ctx()), "No");
    frame_of(|ui| app.show_delete_question(ui.ctx()), &ctx, click_in(no));

    assert!(app.link(85).is_some(), "the connection stays open");
    assert!(
        store(&app)
            .profiles()
            .expect("profiles")
            .iter()
            .any(|profile| profile.id == Some(85)),
        "and the profile stays saved"
    );
    assert!(
        texts(|ui| app.show_delete_question(ui.ctx()))
            .iter()
            .all(|shown| shown != "Yes"),
        "the question is over"
    );
}

// Disconnect on a profile in the tree closes that connection and no other: closing the one the
// user is not looking at drops the query running there.
#[test]
fn disconnecting_a_profile_in_the_tree_closes_only_its_link() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(86), "", "shop", Environment::Test, false),
        "shop",
    );
    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(87), "", "orders", Environment::Test, false),
        "reporting",
    );

    app.apply_tree_action(TreeAction::Disconnect(86));

    assert!(app.link(86).is_none(), "the profile is closed");
    assert!(app.link(87).is_some(), "the other connection stays open");
    assert!(
        disconnect_sent(&sent_shop),
        "its thread is asked to hang up"
    );
    assert!(!disconnect_sent(&sent_orders), "and no other thread");
}

// the object tree hangs under its own profile: a table clicked there gets a tab that runs on that
// connection, not on the one the tab on screen belongs to.
#[test]
fn a_table_opened_in_a_tree_runs_on_the_connection_it_hangs_under() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(88), "", "shop", Environment::Test, false),
        "shop",
    );
    let (_sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(89), "", "orders", Environment::Test, false),
        "reporting",
    );
    app.tabs.select(0);

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 88,
        ask: TreeAsk::Objects(ExplorerAction::OpenTable {
            database: "shop".to_owned(),
            schema: "dbo".to_owned(),
            name: "orders".to_owned(),
        }),
    });

    assert_eq!(
        app.tabs.active().profile_id,
        Some(88),
        "the tab belongs to the connection the tree hangs under"
    );
    let (sql, _) = sent_execute(&sent_shop);
    assert!(
        sql.contains("[shop].[dbo].[orders]"),
        "and its query runs there: {sql}"
    );
}

// the bar's database is a choice of the databases that connection listed: picking one moves that
// connection, and a list taken from another connection offers databases that server does not have.
#[test]
fn the_bar_lists_the_databases_of_its_connection_and_switches_to_the_one_picked() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, false),
        "master",
    );
    let request_id = sent
        .try_iter()
        .find_map(|command| match command {
            Command::Explore {
                request_id,
                node: Node::Databases,
            } => Some(request_id),
            _ => None,
        })
        .expect("the tree asks for the databases");
    events
        .send(Event::Explored {
            request_id,
            node: Node::Databases,
            items: vec![item("master"), item("reporting")],
        })
        .unwrap();
    app.drain_events();

    let ctx = egui::Context::default();
    let current = text_center(&ctx, |ui| app.show_connection(ui), "master");
    frame_of(|ui| app.show_connection(ui), &ctx, click_in(current));
    let entry = text_center(&ctx, |ui| app.show_connection(ui), "reporting");
    frame_of(|ui| app.show_connection(ui), &ctx, click_in(entry));

    assert!(
        sent.try_iter().any(|command| matches!(
            &command,
            Command::UseDatabase(database) if database == "reporting"
        )),
        "the picked database goes to that connection"
    );
}

// Ctrl+T opens a tab on the connection the tab on screen runs on: a new tab bound to no connection,
// or to another one, runs its queries somewhere else.
#[test]
fn ctrl_t_opens_a_tab_bound_to_the_connection_of_the_tab_it_comes_from() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    let before = app.tabs.saved().len();

    let ctx = egui::Context::default();
    frame_of(
        |ui| {
            app.show_editor(ui);
        },
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::T,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );

    assert_eq!(app.tabs.saved().len(), before + 1, "a tab of its own");
    assert_eq!(
        app.tabs.active().profile_id,
        Some(STORED_PROFILE),
        "bound to the connection of the tab Ctrl+T came from"
    );
}

// expanding a node of a second connection asks that server: with a tab of the first on screen, an
// ask answered by the first channel lists the wrong server's objects under the second's node.
#[test]
fn expanding_a_node_asks_the_connection_its_tree_hangs_under() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(90), "", "shop", Environment::Test, false),
        "shop",
    );
    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(91), "", "orders", Environment::Test, false),
        "reporting",
    );
    app.tabs.select(0);

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 91,
        ask: TreeAsk::Objects(ExplorerAction::Send(Command::Explore {
            request_id: 7,
            node: Node::Schemas {
                database: "reporting".to_owned(),
            },
        })),
    });

    let asked = |sent: &Receiver<Command>| {
        sent.try_iter().any(|command| {
            matches!(
                command,
                Command::Explore {
                    request_id: 7,
                    node: Node::Schemas { .. }
                }
            )
        })
    };
    assert!(asked(&sent_orders), "the ask goes to its own connection");
    assert!(
        !asked(&sent_shop),
        "and not to the connection the tab on screen runs on"
    );
}

// "Select top 1000" under one connection, with a tab of another on screen: SQL typed into the tab
// that is on screen runs on the server its table does not hang under.
#[test]
fn a_select_from_a_tree_is_typed_into_a_tab_of_that_connection() {
    let (mut app, workers) = app_on_test_workers();
    connect(
        &mut app,
        &workers,
        profile(Some(92), "", "shop", Environment::Test, false),
        "shop",
    );
    connect(
        &mut app,
        &workers,
        profile(Some(93), "", "orders", Environment::Test, false),
        "reporting",
    );
    let sql = "SELECT TOP (1000) * FROM [shop].[dbo].[orders]";

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 92,
        ask: TreeAsk::Objects(ExplorerAction::InsertSql(sql.to_owned())),
    });

    assert_eq!(
        app.tabs.active().profile_id,
        Some(92),
        "a tab of the connection the table hangs under"
    );
    assert_eq!(app.tabs.active().editor.text, sql);
}

// a definition asked for under one connection answers in a tab of that connection: a tab bound to
// the one on screen runs the source it shows somewhere else.
#[test]
fn a_definition_answer_opens_a_tab_of_the_connection_it_was_asked_for() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(94), "", "shop", Environment::Test, false),
        "shop",
    );
    let (_sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(95), "", "orders", Environment::Test, false),
        "reporting",
    );

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 94,
        ask: TreeAsk::Objects(ExplorerAction::ScriptDefinition {
            database: "shop".to_owned(),
            schema: "dbo".to_owned(),
            name: "orders".to_owned(),
        }),
    });
    let request_id = sent_shop
        .try_iter()
        .find_map(|command| match command {
            Command::Definition { request_id, .. } => Some(request_id),
            _ => None,
        })
        .expect("the tree asks for the source");
    events_shop
        .send(Event::Definition {
            request_id,
            text: "CREATE VIEW [dbo].[orders] AS SELECT 1".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().profile_id,
        Some(94),
        "the source lands on the connection it was asked for"
    );
    assert_eq!(
        app.tabs.active().editor.text,
        "CREATE VIEW [dbo].[orders] AS SELECT 1"
    );
}

// one database list that every answer overwrites, or a list kept under the connection on screen
// instead of the one that answered, offers a bar databases that server does not have and leaves out
// the ones it does.
#[test]
fn the_bar_offers_the_databases_of_its_own_connection() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_erp, events_erp) = connect(
        &mut app,
        &workers,
        profile(Some(96), "", "erp", Environment::Test, false),
        "shop",
    );
    let (sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(97), "", "shop", Environment::Test, false),
        "orders",
    );
    let asked_databases = |sent: &Receiver<Command>| {
        sent.try_iter().find_map(|command| match command {
            Command::Explore {
                request_id,
                node: Node::Databases,
            } => Some(request_id),
            _ => None,
        })
    };
    let answers = |events: &Sender<Event>, request_id: u64, names: [&str; 2]| {
        events
            .send(Event::Explored {
                request_id,
                node: Node::Databases,
                items: names.map(item).to_vec(),
            })
            .unwrap();
    };
    let erp = asked_databases(&sent_erp).expect("the tree asks for the databases");
    let shop = asked_databases(&sent_shop).expect("and so does the second connection");
    answers(&events_erp, erp, ["shop", "archive"]);
    answers(&events_shop, shop, ["orders", "ledger"]);
    app.drain_events();

    // the databases the bar of the connection on screen offers, its selector opened.
    let offered = |app: &mut App, database: &str| {
        let ctx = egui::Context::default();
        let current = text_center(&ctx, |ui| app.show_connection(ui), database);
        frame_of(|ui| app.show_connection(ui), &ctx, click_in(current));
        frame_of(|ui| app.show_connection(ui), &ctx, Vec::new())
    };

    let of_shop = offered(&mut app, "orders");
    assert!(
        names(&of_shop, "ledger"),
        "the connection on screen offers its own databases: {of_shop:?}"
    );
    assert!(
        !names(&of_shop, "archive"),
        "and not those the other connection listed: {of_shop:?}"
    );

    app.tabs.select(0);
    let of_erp = offered(&mut app, "shop");
    assert!(
        names(&of_erp, "archive"),
        "the other connection keeps the list it answered with: {of_erp:?}"
    );
    assert!(
        !names(&of_erp, "ledger"),
        "and not the list of the one on screen: {of_erp:?}"
    );
}

// a delete the store refuses leaves the connection open: closing it while its row stays makes a
// profile the tree still lists look disconnected.
#[test]
fn a_delete_the_store_refuses_leaves_the_connection_open() {
    let (mut app, _sent, _events) = app_on_channels(None, Some(NOT_SAVED.to_owned()));

    app.delete(STORED_PROFILE);

    assert!(
        app.link(STORED_PROFILE).is_some(),
        "the row is still there, so its connection stays"
    );
    assert!(status_says(&mut app, NOT_SAVED), "and the reason is shown");
}

// the star clicked in one connection's tree is read back into that connection: read into the one
// the tab on screen runs on, the tree the user clicked keeps showing no star.
#[test]
fn a_star_clicked_in_a_tree_belongs_to_that_connection() {
    let (mut app, workers) = app_on_test_workers();
    connect(
        &mut app,
        &workers,
        profile(Some(100), "", "shop", Environment::Test, false),
        "shop",
    );
    connect(
        &mut app,
        &workers,
        profile(Some(101), "", "erp", Environment::Test, false),
        "reporting",
    );
    app.tabs.select(0);

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 101,
        ask: TreeAsk::Objects(ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: TableRef {
                schema: "dbo".to_owned(),
                name: "orders".to_owned(),
            },
        }),
    });

    let starred = |app: &App, profile_id: i64| {
        app.link(profile_id)
            .is_some_and(|link| link.favorites.values().any(|tables| !tables.is_empty()))
    };
    assert!(
        starred(&app, 101),
        "the tree that was clicked holds its star"
    );
    assert!(
        !starred(&app, 100),
        "and not the connection the tab on screen runs on"
    );
}

// the confirm-before-write switch clicked in one connection's tree belongs to that connection: set
// on the connection the tab on screen runs on, the menu the user clicked keeps its old answer.
#[test]
fn the_confirm_writes_switch_of_a_tree_belongs_to_that_connection() {
    let (mut app, workers) = app_on_test_workers();
    connect(
        &mut app,
        &workers,
        profile(Some(102), "", "shop", Environment::Test, false),
        "shop",
    );
    connect(
        &mut app,
        &workers,
        profile(Some(103), "", "erp", Environment::Test, false),
        "reporting",
    );
    app.tabs.select(0);

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 103,
        ask: TreeAsk::Objects(ExplorerAction::SetConfirmWrites {
            database: "reporting".to_owned(),
            on: true,
        }),
    });

    let confirmed = |app: &App, profile_id: i64| {
        app.link(profile_id)
            .is_some_and(|link| link.confirm_writes.values().any(|on| *on))
    };
    assert!(
        confirmed(&app, 103),
        "the tree that was clicked holds its answer"
    );
    assert!(
        !confirmed(&app, 102),
        "and not the connection the tab on screen runs on"
    );
}

// Alt+Enter in the quick search shows the object in the tree of the connection its tab runs on: the
// key, the palette closing and the row on screen and lit are one path. A `Reveal` that reaches no
// explorer, a palette left open over the editor, or a tree that never asks for the frame that opens
// the branch, all fail here.
#[test]
fn alt_enter_in_the_palette_shows_the_object_in_the_tree() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "Sales");
    let ctx = egui::Context::default();
    // a branch opens with an animation, and egui clips a body that is still animating to the height
    // it had the frame before
    ctx.global_style_mut(|style| style.animation_time = 0.0);

    frame(&mut app, &ctx, Vec::new());
    let (request_id, node) = sent_explore(&sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("Sales")],
        })
        .unwrap();
    app.drain_events();
    frame(&mut app, &ctx, Vec::new());
    let database = text_center(&ctx, |ui| app.show_panels(ui), "Sales");
    frame(&mut app, &ctx, press_and_release(database));
    let tables = tables(60);
    let last = "t059";
    answer_contents(
        &mut app,
        &sent,
        &events,
        &tables
            .iter()
            .map(|name| ("pay", name.as_str(), ObjectKind::Table))
            .collect::<Vec<_>>(),
    );
    // the quick search reads the objects the DB thread read for `Sales`
    seed(
        &mut app,
        &events,
        "Sales",
        tables.iter().map(|name| table("pay", name)).collect(),
    );
    frame(&mut app, &ctx, Vec::new());
    frame(&mut app, &ctx, Vec::new());
    let drawn = panels_and_search(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, "Sales") && !names(&drawn, last),
        "the schema is closed and its last row is nowhere: {drawn:?}"
    );

    // Ctrl+P, the object typed, Alt+Enter
    panels_and_search(&mut app, &ctx, vec![catalog::ctrl_p()]);
    panels_and_search(&mut app, &ctx, catalog::typed(last));
    let drawn = panels_and_search(&mut app, &ctx, vec![alt_enter()]);
    assert!(
        shown(&drawn, "pay.t059"),
        "the palette is open, typed: {drawn:?}"
    );

    // the frame of the ask opens the branch; egui lands a scroll target two frames later
    panels_and_search(&mut app, &ctx, Vec::new());
    panels_and_search(&mut app, &ctx, Vec::new());
    let drawn = panels_and_search(&mut app, &ctx, Vec::new());
    assert!(
        !shown(&drawn, "pay.t059"),
        "the palette closed on the key: {drawn:?}"
    );
    assert!(names(&drawn, last), "the row is on screen: {drawn:?}");

    let centre = text_center(&ctx, |ui| app.show_panels(ui), last);
    let lit = ctx
        .global_style()
        .visuals
        .selection
        .stroke
        .color
        .gamma_multiply(0.35);
    // the light fades on the wall clock: a loaded test machine draws these frames late, so the band
    // is the accent at any strength from half to full
    let still_lit = |fill: egui::Color32| {
        let strength = f32::from(fill.a()) / f32::from(lit.a());
        (0.5..=1.05).contains(&strength) && near(fill, lit.gamma_multiply(strength.min(1.0)))
    };
    assert!(
        panel_rects(&mut app, &ctx)
            .iter()
            .any(|band| band.rect.contains(centre) && still_lit(band.fill)),
        "and the row is painted in the highlight"
    );
}
