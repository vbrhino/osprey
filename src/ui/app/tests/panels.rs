use super::*;
use crate::store::favorites::SchemaMark;
use crate::store::settings::TreeView;
use crate::ui::icons;

// the tree's answers are not query events: an `Explored` the tree never saw leaves its branch
// on "loading…" forever, and one it did see would otherwise be asked again every frame.
#[test]
fn an_explored_answer_fills_the_tree_and_is_not_asked_again() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    app.drain_events();
    let (request_id, node) = sent_explore(&sent);
    assert_eq!(
        node,
        Node::Databases,
        "a connection starts at its databases"
    );

    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("reporting")],
        })
        .unwrap();
    app.drain_events();

    assert!(names(&texts(|ui| app.show_panels(ui)), "reporting"));
    assert!(
        sent.try_recv().is_err(),
        "a node that was answered is not asked for again"
    );
}

// the tree is loaded per connection: after a disconnect its databases belong to nothing, and a
// connection that reuses the old cache shows objects the user can no longer query.
#[test]
fn a_new_connection_starts_the_tree_over_and_a_disconnect_empties_it() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, events) =
        open_connection(&mut app, &workers, stored_profile(Environment::Test, false));
    let (request_id, node) = sent_explore(&sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("reporting")],
        })
        .unwrap();
    app.drain_events();
    assert!(names(&texts(|ui| app.show_panels(ui)), "reporting"));

    events.send(Event::Disconnected).unwrap();
    app.drain_events();
    assert!(
        !names(&texts(|ui| app.show_panels(ui)), "reporting"),
        "without a connection its databases are gone"
    );

    let (sent, _) = open_connection(&mut app, &workers, stored_profile(Environment::Test, false));
    let (request_id, node) = sent_explore(&sent);
    assert_eq!(node, Node::Databases, "the new server is listed again");
    assert_eq!(
        request_id, 0,
        "the new connection asks with an id of its own tree"
    );
    assert!(
        !names(&texts(|ui| app.show_panels(ui)), "reporting"),
        "the previous server's databases are gone"
    );
}

// a connection can open while the answers of the one before it are still on their way: without
// the reset on `Connected`, the tree keeps drawing the server the user left.
#[test]
fn a_second_connection_starts_the_tree_over_without_a_disconnect() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    app.drain_events();
    let (request_id, node) = sent_explore(&sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("reporting")],
        })
        .unwrap();
    app.drain_events();
    assert!(names(&texts(|ui| app.show_panels(ui)), "reporting"));

    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2025".to_owned(),
        })
        .unwrap();
    app.drain_events();
    let (request_id, node) = sent_explore(&sent);
    assert_eq!(node, Node::Databases, "the new server is listed again");
    assert_eq!(request_id, 1, "the old request is not still pending");

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        !names(&drawn, "reporting"),
        "the previous server's databases are gone"
    );
    assert!(
        names(&drawn, "loading…"),
        "the tree waits for the answer it just asked for"
    );
}

// two connections ask the same node under the same request id: an answer taken into the tree of
// the other one shows the user databases of a server they are not looking at.
#[test]
fn a_tree_answer_belongs_to_the_connection_that_sent_it() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, events_shop) = open_connection(
        &mut app,
        &workers,
        profile(Some(31), "", "shop", Environment::Test, false),
    );
    let (sent_orders, events_orders) = open_connection(
        &mut app,
        &workers,
        profile(Some(32), "", "orders", Environment::Test, false),
    );
    let (request_id, node) = sent_explore(&sent_shop);
    let (awaited, _) = sent_explore(&sent_orders);
    assert_eq!(
        request_id, awaited,
        "both connections ask their databases under the same id"
    );

    events_shop
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("reporting")],
        })
        .unwrap();
    app.drain_events();

    // the filter leaves one branch on screen: both connections hang under the same tree, so a
    // database of the other one is only noticed when this branch is the one drawn.
    app.tree_filter = "shop".to_owned();
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        names(&drawn, "reporting"),
        "the answer of its own connection fills that tree: {drawn:?}"
    );

    app.tree_filter = "orders".to_owned();
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        !names(&drawn, "reporting"),
        "the answer of the other connection is not taken into this tree: {drawn:?}"
    );
    assert!(
        names(&drawn, "loading…"),
        "this tree still waits for the request it made itself"
    );

    events_orders
        .send(Event::Explored {
            request_id: awaited,
            node: Node::Databases,
            items: vec![item("current")],
        })
        .unwrap();
    app.drain_events();
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        names(&drawn, "current"),
        "the answer this connection waited on arrives: {drawn:?}"
    );
}

// the log belongs to the database queries run in: after a switch the panel would still list
// the queries of the database the user left, and re-running one writes it into the new one.
#[test]
fn a_context_change_reloads_the_log_for_the_new_database() {
    let (mut app, _sent, events) = app_on_test_channels();
    let master = DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    };
    let reporting = DbKey {
        server_name: "example.test".to_owned(),
        database: "reporting".to_owned(),
    };
    store(&app).record_query(&master, "SELECT 1", 1).unwrap();
    store(&app).record_query(&reporting, "SELECT 2", 2).unwrap();
    connect_to(&mut app, "example.test", "master");

    events.send(Event::ContextChanged(reporting)).unwrap();
    app.drain_events();

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(names(&drawn, "SELECT 2"), "{drawn:?}");
    assert!(
        !names(&drawn, "SELECT 1"),
        "the log of the database that was left is gone"
    );
}

// the log in the side panel belongs to the connection of the tab on screen: a list that stays when
// a tab of another connection comes over offers queries the user cannot run there.
#[test]
fn switching_to_a_tab_of_another_connection_shows_that_connections_log() {
    let (mut app, workers) = app_on_test_workers();
    connect(
        &mut app,
        &workers,
        profile(Some(41), "", "shop", Environment::Test, false),
        "shop",
    );
    app.run("SELECT 1".to_owned());
    connect(
        &mut app,
        &workers,
        profile(Some(42), "", "orders", Environment::Test, false),
        "reporting",
    );
    app.run("SELECT 2".to_owned());

    app.tabs.select(0);
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(names(&drawn, "SELECT 1"), "{drawn:?}");
    assert!(
        !names(&drawn, "SELECT 2"),
        "the log of the connection the tab left is gone"
    );
}

// the log in the panel belongs to the connection of the tab on screen: a connection running in the
// background that moves to another database must not replace the list the user is looking at.
#[test]
fn a_background_connection_that_moves_does_not_replace_the_log_on_screen() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(71), "", "shop", Environment::Test, false),
        "shop",
    );
    app.run("SELECT 1".to_owned());
    let (_sent_orders, events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(72), "", "orders", Environment::Test, false),
        "reporting",
    );
    app.run("SELECT 2".to_owned());

    app.tabs.select(0);
    assert!(
        names(&texts(|ui| app.show_panels(ui)), "SELECT 1"),
        "the log of the tab on screen is the one it runs in"
    );

    events_orders
        .send(Event::ContextChanged(test_key("sandbox")))
        .unwrap();
    app.drain_events();

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(names(&drawn, "SELECT 1"), "{drawn:?}");
    assert!(
        !names(&drawn, "SELECT 2"),
        "the background connection's log does not come over it"
    );
}

// the status line speaks for the connection of the tab on screen: a connection running in the
// background that cannot use one of its databases, or that opens again, has nothing to say there.
#[test]
fn a_background_connection_says_nothing_in_the_status_line() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(73), "", "shop", Environment::Production, false),
        "shop",
    );
    let (_sent_orders, events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(74), "", "orders", Environment::Production, false),
        "reporting",
    );
    app.tabs.select(0);

    events_shop
        .send(Event::UseFailed {
            database: "warehouse".to_owned(),
            message: "cannot open".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        status_says(&mut app, "cannot use warehouse: cannot open"),
        "the connection on screen says what it cannot use"
    );

    events_orders
        .send(Event::UseFailed {
            database: "sandbox".to_owned(),
            message: "cannot open".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        !status_says(&mut app, "cannot use sandbox: cannot open"),
        "the connection in the background keeps its own failure to itself"
    );

    events_orders
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        status_says(&mut app, "cannot use warehouse: cannot open"),
        "and a connection opening elsewhere does not wipe the failure on screen"
    );
}

// a store that will not answer for one connection is a failure of that connection: the setting and
// the starred tables of a connection in the background leave the status line of the one on screen
// alone, and are said when that connection comes over.
#[test]
fn a_background_connection_keeps_its_store_failures_to_itself() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(75), "", "shop", Environment::Production, false),
        "shop",
    );
    let (_sent_orders, events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(76), "", "orders", Environment::Production, false),
        "reporting",
    );
    app.tabs.select(0);
    store_that_takes_no_settings(store(&app));
    store_that_reads_no_favorites(store(&app));

    events_orders
        .send(Event::ContextChanged(test_key("sandbox")))
        .unwrap();
    app.drain_events();
    assert!(
        !status_says(&mut app, "confirm writes is not saved"),
        "the setting of the background connection is not said here"
    );
    assert!(
        !status_says(&mut app, "favorites are not shown"),
        "and neither are its starred tables"
    );

    events_shop
        .send(Event::ContextChanged(test_key("warehouse")))
        .unwrap();
    app.drain_events();
    assert!(
        status_says(&mut app, "confirm writes is not saved"),
        "the connection on screen says the setting is not kept"
    );
    assert!(
        status_says(&mut app, "favorites are not shown"),
        "the connection on screen says both"
    );
}

// the starred tables are read per server: without a reload when the connection names itself,
// the ★ Favorites branch stays empty until the app restarts.
#[test]
fn a_context_change_brings_back_the_starred_tables_of_the_server() {
    let (mut app, _sent, events) = app_on_test_channels();
    store(&app)
        .set_favorite_table(
            &DbKey {
                server_name: "example.test".to_owned(),
                database: "reporting".to_owned(),
            },
            &TableRef {
                schema: "dbo".to_owned(),
                name: "Invoice".to_owned(),
            },
            true,
        )
        .unwrap();

    events
        .send(Event::ContextChanged(DbKey {
            server_name: "example.test".to_owned(),
            database: "reporting".to_owned(),
        }))
        .unwrap();
    app.drain_events();

    assert_eq!(
        link_mut(&mut app)
            .favorites
            .get("reporting")
            .map(|tables| tables
                .iter()
                .map(|table| table.name.as_str())
                .collect::<Vec<_>>()),
        Some(vec!["Invoice"]),
        "the tree draws from what the store holds for this server"
    );
}

// a star belongs to the server the connection is on and to the database the tree names, which
// need not be the one queries run in; without reading the stars back, the row loses its ★.
#[test]
fn starring_a_table_writes_it_under_the_connected_server_and_shows_it_again() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    let table = TableRef {
        schema: "dbo".to_owned(),
        name: "Invoice".to_owned(),
    };

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: table.clone(),
        },
    );

    let starred = store(&app).favorite_tables("example.test").unwrap();
    assert_eq!(
        starred.get("reporting"),
        Some(&vec![table.clone()]),
        "the star is written under the connected server, in the database the tree names"
    );
    assert_eq!(
        link_mut(&mut app).favorites,
        starred,
        "the tree draws from what the store now holds"
    );

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table,
        },
    );
    assert!(
        link_mut(&mut app).favorites.is_empty(),
        "the second toggle removes the star"
    );
    assert!(
        store(&app)
            .favorite_tables("example.test")
            .unwrap()
            .is_empty(),
        "and the store forgets it"
    );
}

// the tree is the only place a starred table shows its star: a favorite that never reaches the
// row, or a branch drawn without it, leaves the user starring the same table a second time.
#[test]
fn a_starred_table_shows_its_star_in_the_tree() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    let ctx = egui::Context::default();
    // a database opens with an animation, and egui clips a body that is still animating to the
    // height it had the frame before; the test has no reason to sit out that animation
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
    link_mut(&mut app).favorites.insert(
        "Sales".to_owned(),
        vec![TableRef {
            schema: "dbo".to_owned(),
            name: "Invoice".to_owned(),
        }],
    );

    frame(&mut app, &ctx, Vec::new());
    let database = text_center(&ctx, |ui| app.show_panels(ui), "Sales");
    frame(&mut app, &ctx, press_and_release(database));
    let favorites = text_center(
        &ctx,
        |ui| app.show_panels(ui),
        &format!("{} Favorites", icons::STAR),
    );
    frame(&mut app, &ctx, press_and_release(favorites));

    let drawn = frame(&mut app, &ctx, Vec::new());
    assert!(
        drawn
            .iter()
            .any(|text| text == &format!("{}{}Invoice", icons::STAR, icons::TABLE)),
        "the starred row is one label of star, kind glyph and name: {drawn:?}"
    );
}

// a database switch that failed leaves the queries running in the database the user was in:
// without the reason in the status line, in red, the switch reads as if it worked.
#[test]
fn a_failed_database_switch_shows_in_the_status_line_in_red() {
    let (mut app, _sent, events) = app_on_test_channels();
    events
        .send(Event::UseFailed {
            database: "reporting".to_owned(),
            message: "Cannot alter the database 'reporting'.".to_owned(),
        })
        .unwrap();
    app.drain_events();

    let drawn = colored(|ui| app.show_status(ui));
    let failure = (
        "cannot use reporting: Cannot alter the database 'reporting'.".to_owned(),
        egui::Visuals::light().error_fg_color,
    );
    assert!(drawn.contains(&failure), "{drawn:?}");

    events
        .send(Event::ContextChanged(DbKey {
            server_name: "example.test".to_owned(),
            database: "reporting".to_owned(),
        }))
        .unwrap();
    app.drain_events();
    assert!(
        !colored(|ui| app.show_status(ui)).contains(&failure),
        "the switch that worked retires the failure before it"
    );
}

// the tree and the log frame the editor instead of eating it: their widths are what the card asks
// for, and both are drawn while no connection is open, because the tree is where one is opened.
#[test]
fn the_panels_always_frame_the_editor_and_take_their_widths() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        names(&drawn, "filter connections"),
        "no connection open: the tree is still there: {drawn:?}"
    );
    assert!(names(&drawn, "filter queries"), "{drawn:?}");

    connect_to(&mut app, "example.test", "master");
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(names(&drawn, "filter objects"), "{drawn:?}");
    let middle = middle_width(|ui| app.show_panels(ui));
    assert!(
        (middle - (1200.0 - CONNECTIONS_WIDTH - SIDE_WIDTH)).abs() <= 2.0,
        "the two panels leave {middle} px of the 1200 px window to the editor"
    );
}

// a row of the log loads its SQL on a click and runs it on a double click: a Run that only
// filled the editor leaves the user clicking again, and without the editor the query they are
// watching has no text above it.
#[test]
fn a_history_row_loads_its_sql_and_a_double_click_runs_it() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.apply_history_action(HistoryAction::Load("SELECT 1".to_owned()));
    assert_eq!(app.tabs.active().editor.text, "SELECT 1");
    assert!(sent.try_recv().is_err(), "a load runs nothing");

    app.apply_history_action(HistoryAction::Run("SELECT 2".to_owned()));
    assert_eq!(app.tabs.active().editor.text, "SELECT 2");
    let Command::Execute { query_id, sql, .. } = sent.try_recv().expect("a run goes to the worker")
    else {
        panic!("HistoryAction::Run starts a query");
    };
    assert_eq!(
        query_id,
        link_mut(&mut app).session.query_id,
        "the worker answers under the id the session counts"
    );
    assert_eq!(sql, "SELECT 2");
}

// a star or a delete that never reaches the store comes back next frame, and one that reaches
// it without the list being read back keeps showing the row as it was.
#[test]
fn starring_or_deleting_a_history_entry_writes_the_store_and_redraws_the_list() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let key = DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    };
    store(&app).record_query(&key, "SELECT 1", 1).unwrap();
    store(&app).record_query(&key, "SELECT 2", 2).unwrap();
    connect_to(&mut app, "example.test", "master");
    let entries = store(&app).history(&key, "", HISTORY_LIMIT).unwrap();
    let id = entries
        .iter()
        .find(|entry| entry.sql == "SELECT 1")
        .unwrap()
        .id;

    app.apply_history_action(HistoryAction::SetFavorite { id, favorite: true });
    assert!(
        store(&app).history(&key, "", HISTORY_LIMIT).unwrap()[0].favorite,
        "the starred entry is first, so the store shows the star"
    );
    let stars: Vec<egui::Color32> = colored(|ui| app.show_panels(ui))
        .into_iter()
        .filter(|(text, _)| text == icons::STAR)
        .map(|(_, color)| color)
        .collect();
    assert_eq!(stars.len(), 2, "one star per row of the log");
    assert_ne!(
        stars[0], stars[1],
        "the starred row shows its star in another colour than the row that is not starred"
    );

    app.apply_history_action(HistoryAction::Delete(id));
    assert_eq!(
        store(&app).history(&key, "", HISTORY_LIMIT).unwrap().len(),
        1,
        "the row is gone from the store"
    );
    let drawn = texts(|ui| app.show_panels(ui));
    assert!(!names(&drawn, "SELECT 1"), "and from the list");
}

// the filter box belongs to the panel but the list comes from the store: a filter that never
// reaches the query leaves every query on screen while the user thinks they narrowed the list.
#[test]
fn typing_in_the_history_filter_narrows_the_list() {
    let (mut app, _sent, events) = app_on_test_channels();
    let key = DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    };
    store(&app).record_query(&key, "SELECT 1", 1).unwrap();
    store(&app)
        .record_query(&key, "SELECT 2 FROM invoices", 2)
        .unwrap();
    connect_to(&mut app, "example.test", "master");
    events.send(Event::ContextChanged(key)).unwrap();
    app.drain_events();

    let ctx = egui::Context::default();
    let filter = text_center(&ctx, |ui| app.show_panels(ui), "filter queries");
    frame(&mut app, &ctx, vec![click_at(filter)]);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::Text("invoices".to_owned())],
    );
    let drawn = frame(&mut app, &ctx, Vec::new());

    assert!(names(&drawn, "SELECT 2 FROM invoices"), "{drawn:?}");
    assert!(!names(&drawn, "SELECT 1"), "the filter reaches the store");
}

// a star, a query or a delete the store refuses has to say so where the user looks: losing one
// silently is how the log starts missing entries nobody can explain.
#[test]
fn a_panel_that_cannot_write_the_store_says_so_in_the_status_line() {
    let (mut app, _sent, _events) = app_on_test_channels();
    store(&app)
        .conn()
        .execute(
            "ALTER TABLE favorite_tables RENAME TO gone_favorite_tables",
            [],
        )
        .unwrap();
    store(&app)
        .conn()
        .execute("ALTER TABLE history RENAME TO gone_history", [])
        .unwrap();
    connect_to(&mut app, "example.test", "master");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: TableRef {
                schema: "dbo".to_owned(),
                name: "Invoice".to_owned(),
            },
        },
    );
    assert!(
        texts(|ui| app.show_status(ui))
            .iter()
            .any(|text| text.starts_with("favorites are not saved: ")),
        "the star the store refused reaches the status line"
    );

    app.apply_history_action(HistoryAction::SetFavorite {
        id: 1,
        favorite: true,
    });
    assert!(
        texts(|ui| app.show_status(ui))
            .iter()
            .any(|text| text.starts_with("the query is not starred: ")),
        "the star the store refused reaches the status line"
    );

    app.apply_history_action(HistoryAction::Delete(1));
    assert!(
        texts(|ui| app.show_status(ui))
            .iter()
            .any(|text| text.starts_with("the query is not deleted: ")),
        "the delete the store refused reaches the status line"
    );
}

// a switch whose lists could not be read says so where the user looks, and stops saying it once
// the store answers again: a red line that never leaves reads as if nothing worked.
#[test]
fn a_panel_that_cannot_read_the_store_says_so_until_the_store_answers_again() {
    let (mut app, _sent, events) = app_on_test_channels();
    store(&app)
        .conn()
        .execute("ALTER TABLE history RENAME TO gone_history", [])
        .unwrap();
    store(&app)
        .conn()
        .execute(
            "ALTER TABLE favorite_tables RENAME TO gone_favorite_tables",
            [],
        )
        .unwrap();
    let key = DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    };

    events.send(Event::ContextChanged(key.clone())).unwrap();
    app.drain_events();
    let drawn = texts(|ui| app.show_status(ui));
    for prefix in ["history is not shown: ", "favorites are not shown: "] {
        assert!(
            drawn.iter().any(|text| text.starts_with(prefix)),
            "{prefix} in {drawn:?}"
        );
    }

    store(&app)
        .conn()
        .execute("ALTER TABLE gone_history RENAME TO history", [])
        .unwrap();
    store(&app)
        .conn()
        .execute(
            "ALTER TABLE gone_favorite_tables RENAME TO favorite_tables",
            [],
        )
        .unwrap();
    events.send(Event::ContextChanged(key)).unwrap();
    app.drain_events();
    let drawn = texts(|ui| app.show_status(ui));
    for prefix in ["history is not shown: ", "favorites are not shown: "] {
        assert!(
            !drawn.iter().any(|text| text.starts_with(prefix)),
            "{prefix} still in {drawn:?}"
        );
    }
}

// a star clicked before the connection named its database has no server to star it on: writing
// it under an empty name files it where no reload will ever look.
#[test]
fn a_star_without_a_context_writes_nothing() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: TableRef {
                schema: "dbo".to_owned(),
                name: "Invoice".to_owned(),
            },
        },
    );

    let rows: i64 = store(&app)
        .conn()
        .query_row("SELECT count(*) FROM favorite_tables", [], |row| row.get(0))
        .expect("favorite table count");
    assert_eq!(rows, 0, "no server named: no star written");
    assert!(link_mut(&mut app).favorites.is_empty(), "and none shown");
}

// every node below the databases is asked for by the tree, not by the app: a command the tree
// asks for and the app drops leaves that branch on "loading…" for the whole connection.
#[test]
fn a_tree_command_goes_to_the_worker() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::Send(Command::Explore {
            request_id: 7,
            node: Node::Schemas {
                database: "reporting".to_owned(),
            },
        }),
    );

    let Command::Explore { request_id, node } =
        sent.try_recv().expect("the tree's command goes out")
    else {
        panic!("ExplorerAction::Send asks the worker");
    };
    assert_eq!(request_id, 7);
    assert_eq!(
        node,
        Node::Schemas {
            database: "reporting".to_owned()
        }
    );
}

// the tree's "SELECT top 1000" is the shortest way to a first query: an inserted statement that
// is dropped leaves the user with an empty editor after clicking a table.
#[test]
fn a_tree_select_lands_in_the_editor() {
    let (mut app, _sent, _events) = app_on_test_channels();

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::InsertSql(
            "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice];".to_owned(),
        ),
    );

    assert_eq!(
        app.tabs.active().editor.text,
        "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice];"
    );
}

// the log is where the next re-run comes from: without a read after the store took the query, it
// only shows up after a database switch or an edit of the filter.
#[test]
fn a_run_shows_up_in_the_log_it_just_wrote() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.run("SELECT 123".to_owned());

    assert!(names(&texts(|ui| app.show_panels(ui)), "SELECT 123"));
}

// the log asks the store for a fixed number of queries: fewer and the user loses the older ones
// with no way to reach them, more and every switch pays for rows nobody scrolls to.
#[test]
fn the_log_lists_the_last_five_hundred_queries() {
    let (mut app, _sent, events) = app_on_test_channels();
    let key = DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    };
    for index in 0..=500 {
        store(&app)
            .record_query(&key, &format!("SELECT {index}"), index as i64)
            .unwrap();
    }
    connect_to(&mut app, "example.test", "master");
    events.send(Event::ContextChanged(key)).unwrap();
    app.drain_events();

    let drawn = panels_in_window(&mut app, 20_000.0);
    assert_eq!(
        drawn.iter().filter(|text| **text == icons::STAR).count(),
        500,
        "one row per query the store gave back"
    );
}

// a red "cannot use …" belongs to the connection that failed: after a reconnect or a disconnect
// it describes a server the user is no longer on.
#[test]
fn a_failed_database_switch_is_retired_by_a_reconnect_and_a_disconnect() {
    let (mut app, _sent, events) = app_on_test_channels();
    let failed = |app: &mut App| {
        texts(|ui| app.show_status(ui))
            .iter()
            .any(|text| text.starts_with("cannot use reporting: "))
    };
    let refusal = || Event::UseFailed {
        database: "reporting".to_owned(),
        message: "Cannot alter the database 'reporting'.".to_owned(),
    };

    events.send(refusal()).unwrap();
    app.drain_events();
    assert!(failed(&mut app), "the failure is on the status line");

    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(!failed(&mut app), "a new connection retires it");

    events.send(refusal()).unwrap();
    app.drain_events();
    assert!(failed(&mut app), "and a new failure is shown again");

    events.send(Event::Disconnected).unwrap();
    app.drain_events();
    assert!(!failed(&mut app), "a closed connection retires it");
}

/// A press of the secondary button at `pos`: the way a context menu opens.
fn right_click_in(pos: egui::Pos2) -> Vec<egui::Event> {
    let pressed = |pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Secondary,
        modifiers: egui::Modifiers::NONE,
    };
    vec![
        egui::Event::PointerMoved(pos),
        pressed(true),
        pressed(false),
    ]
}

/// Answers the node the tree just asked for with `items`.
fn answer_tree(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>, items: Vec<Item>) {
    let (request_id, node) = sent_explore(sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items,
        })
        .unwrap();
    app.drain_events();
}

/// The text of the panels once the tree settled: a scroll area lays out rows the frame after they
/// arrive, so the frame right after a change is not the one that shows them.
fn settled(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    frame(app, ctx, Vec::new());
    frame(app, ctx, Vec::new())
}

// a mark set in the tree has to reach the store and come back the way a star does: a row moved only
// in memory is back where it was on the next start, and a tree that re-asks the catalog for a mark
// pays a server query for a change the app made itself.
#[test]
fn hiding_a_schema_in_the_tree_marks_it_in_the_store_and_moves_it_without_asking_again() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    let ctx = egui::Context::default();
    // a database opens with an animation, and egui clips a body that is still animating to the
    // height it had the frame before; the test has no reason to sit out that animation
    ctx.global_style_mut(|style| style.animation_time = 0.0);

    frame(&mut app, &ctx, Vec::new());
    answer_tree(&mut app, &sent, &events, vec![item("Sales")]);
    frame(&mut app, &ctx, Vec::new());
    let database = text_center(&ctx, |ui| app.show_panels(ui), "Sales");
    frame(&mut app, &ctx, press_and_release(database));
    answer_contents(
        &mut app,
        &sent,
        &events,
        &[
            ("audit", "Ledger", ObjectKind::Table),
            ("dbo", "Ledger", ObjectKind::Table),
        ],
    );
    let drawn = settled(&mut app, &ctx);
    assert!(
        names(&drawn, "audit") && names(&drawn, "dbo"),
        "both schemas are listed: {drawn:?}"
    );

    let schema = text_center(&ctx, |ui| app.show_panels(ui), "audit");
    frame(&mut app, &ctx, right_click_in(schema));
    let drawn = frame(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, "Hide schema"),
        "the row offers to hide it: {drawn:?}"
    );
    let hide = text_center(&ctx, |ui| app.show_panels(ui), "Hide schema");
    frame(&mut app, &ctx, press_and_release(hide));

    let marked = store(&app).schema_marks("example.test").expect("marks");
    assert_eq!(
        marked,
        BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("audit".to_owned(), SchemaMark::Hidden)])
        )]),
        "the mark is written under the database the tree names"
    );
    assert_eq!(
        link_mut(&mut app).schema_marks,
        marked,
        "and read back into that connection"
    );

    let drawn = settled(&mut app, &ctx);
    assert!(
        !names(&drawn, "audit"),
        "the hidden schema is out of the list: {drawn:?}"
    );
    assert!(
        names(&drawn, "Hidden (1)"),
        "under a branch of its own: {drawn:?}"
    );
    assert!(
        sent.try_iter()
            .all(|command| !matches!(command, Command::Explore { .. })),
        "a mark the app made itself costs no catalog query"
    );

    let branch = text_center(&ctx, |ui| app.show_panels(ui), "Hidden (1)");
    frame(&mut app, &ctx, press_and_release(branch));
    let schema = text_center(&ctx, |ui| app.show_panels(ui), "audit");
    frame(&mut app, &ctx, right_click_in(schema));
    let drawn = frame(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, "Unhide schema"),
        "a hidden schema offers to come back: {drawn:?}"
    );
    let unhide = text_center(&ctx, |ui| app.show_panels(ui), "Unhide schema");
    frame(&mut app, &ctx, press_and_release(unhide));

    assert!(
        store(&app)
            .schema_marks("example.test")
            .expect("marks")
            .is_empty(),
        "the mark is removed from the store"
    );
    let drawn = settled(&mut app, &ctx);
    assert!(
        names(&drawn, "audit"),
        "and the schema is back in the list: {drawn:?}"
    );
}

// a mark the store refuses may not move the row anyway: a tree showing a schema hidden that the
// store never kept hides it from the user and brings it back on the next start.
#[test]
fn a_schema_mark_the_store_refuses_leaves_the_tree_as_it_was() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    let held = BTreeMap::from([(
        "Sales".to_owned(),
        BTreeMap::from([("audit".to_owned(), SchemaMark::Favorite)]),
    )]);
    store(&app)
        .set_schema_mark(&test_key("Sales"), "audit", Some(SchemaMark::Favorite))
        .expect("the mark of the tree");
    app.reload_favorites(APP_PROFILE, "example.test");
    store_that_takes_no_marks(store(&app));

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::SetSchemaMark {
            database: "Sales".to_owned(),
            schema: "audit".to_owned(),
            mark: Some(SchemaMark::Hidden),
        },
    );

    assert!(
        status_says(&mut app, "schema marks are not saved: "),
        "the mark the store refused reaches the status line"
    );
    assert_eq!(
        link_mut(&mut app).schema_marks,
        held,
        "the tree keeps the marks it had"
    );
    assert_eq!(
        store(&app).schema_marks("example.test").expect("marks"),
        held,
        "and the store still holds them"
    );

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::SetSchemaMark {
            database: "Sales".to_owned(),
            schema: "audit".to_owned(),
            mark: None,
        },
    );

    assert!(
        status_says(&mut app, "schema marks are not saved: "),
        "the unmark the store refuses is said the same way"
    );
    assert_eq!(
        link_mut(&mut app).schema_marks,
        held,
        "and removing a mark that stays put moves nothing in the tree"
    );
}

// the tree reads two lists from the store: a marks table it cannot read may not take the starred
// tables with it, and the reason belongs where the favourites show theirs.
#[test]
fn a_store_that_reads_no_schema_marks_still_shows_the_starred_tables() {
    let (mut app, _sent, events) = app_on_test_channels();
    store(&app)
        .set_favorite_table(
            &test_key("reporting"),
            &TableRef {
                schema: "dbo".to_owned(),
                name: "Invoice".to_owned(),
            },
            true,
        )
        .expect("a starred table");
    store_that_reads_no_marks(store(&app));

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    assert_eq!(
        link_mut(&mut app)
            .favorites
            .get("reporting")
            .map(|tables| tables.len()),
        Some(1),
        "the starred tables are still read"
    );
    assert!(
        link_mut(&mut app).schema_marks.is_empty(),
        "and there are no marks to draw"
    );
    assert!(
        status_says(&mut app, "schema marks are not shown: "),
        "the reason is said where favourites show theirs"
    );
}

// the other half of the same read: stars the store will not hand over may not cost the tree its
// marked schemas, and with both gone the status line names one thing, not two.
#[test]
fn a_store_that_reads_no_starred_tables_still_shows_the_schema_marks() {
    let (mut app, _sent, events) = app_on_test_channels();
    store(&app)
        .set_schema_mark(&test_key("reporting"), "sales", Some(SchemaMark::Favorite))
        .expect("a marked schema");
    store_that_reads_no_favorites(store(&app));

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    assert_eq!(
        link_mut(&mut app).schema_marks,
        BTreeMap::from([(
            "reporting".to_owned(),
            BTreeMap::from([("sales".to_owned(), SchemaMark::Favorite)])
        )]),
        "the marks are still read"
    );
    assert!(
        status_says(&mut app, "favorites are not shown: "),
        "and the stars are said missing"
    );

    store_that_reads_no_marks(store(&app));
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("favorites are not shown: ")),
        "with both reads failing the stars are named: {drawn:?}"
    );
    assert!(
        !drawn
            .iter()
            .any(|text| text.starts_with("schema marks are not shown: ")),
        "and the status line says one thing, not two: {drawn:?}"
    );
}

// the tree is where the user is looking when they want to write their own query: a tab that takes
// the place of the one on screen loses what they typed there, and a tab bound to another connection
// runs somewhere else than the row they picked.
#[test]
fn new_query_from_a_table_shows_a_fresh_tab_prefilled_for_it() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "sales");
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::NewQuery {
            database: "sales".to_owned(),
            schema: Some("dbo".to_owned()),
            table: Some("orders".to_owned()),
        },
    );

    let text = "SELECT TOP (1000) *\nFROM [dbo].[orders];\n";
    assert_eq!(
        app.tabs.ids().count(),
        2,
        "a tab of its own, not the one on screen"
    );
    let shown = app.tabs.active();
    assert_eq!(shown.title, "orders", "named for its table");
    assert_eq!(
        shown.profile_id,
        Some(APP_PROFILE),
        "bound to the connection the tree hangs under"
    );
    assert_eq!(shown.editor.text, text);
    assert_eq!(
        shown.editor.revealing(),
        Some(text.chars().count()),
        "the cursor waits at the end of the prefill"
    );
    assert_eq!(
        app.tabs.saved()[0].sql,
        "SELECT 1",
        "the tab shown before it keeps what the user typed"
    );
}

// a query on a schema or a database has nothing to prefill, so its tab says where it runs: a tab
// named for nothing, or prefilled with a table the row did not name, leaves the user guessing.
#[test]
fn new_query_from_a_schema_or_a_database_titles_its_tab_and_leaves_it_empty() {
    for (schema, table, title) in [(Some("dbo"), None, "sales.dbo"), (None, None, "sales")] {
        let (mut app, _sent, _events) = app_on_test_channels();
        connect_to(&mut app, "example.test", "sales");

        app.apply_explorer_action(
            APP_PROFILE,
            ExplorerAction::NewQuery {
                database: "sales".to_owned(),
                schema: schema.map(str::to_owned),
                table: table.map(str::to_owned),
            },
        );

        let shown = app.tabs.active();
        assert_eq!(shown.title, title, "the tab of {schema:?} {table:?}");
        assert!(
            shown.editor.text.is_empty(),
            "nothing to prefill: {:?}",
            shown.editor.text
        );
    }
}

// the tree names the database of its row, the connection runs in one of its own: only a connection
// on another database has to move, and asking one that is already there costs a round trip.
#[test]
fn new_query_moves_the_connection_only_when_it_runs_in_another_database() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::NewQuery {
            database: "sales".to_owned(),
            schema: None,
            table: None,
        },
    );
    let moved: Vec<String> = sent
        .try_iter()
        .filter_map(|command| match command {
            Command::UseDatabase(database) => Some(database),
            _ => None,
        })
        .collect();
    assert_eq!(moved, ["sales"], "a connection on master moves to sales");

    connect_to(&mut app, "example.test", "sales");
    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::NewQuery {
            database: "sales".to_owned(),
            schema: Some("dbo".to_owned()),
            table: Some("orders".to_owned()),
        },
    );
    assert!(
        sent.try_iter()
            .all(|command| !matches!(command, Command::UseDatabase(_))),
        "a connection already running in sales is not asked to move"
    );
}

// a read-only connection still gets its query tab: what the tab may run is decided when the query
// runs, not when the tab opens.
#[test]
fn new_query_on_a_read_only_connection_opens_its_tab_too() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Test, true, "sales");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::NewQuery {
            database: "sales".to_owned(),
            schema: Some("dbo".to_owned()),
            table: Some("orders".to_owned()),
        },
    );

    assert_eq!(
        app.tabs.active().editor.text,
        "SELECT TOP (1000) *\nFROM [dbo].[orders];\n",
        "the tab opens and is prefilled as on a writable connection"
    );
    assert!(no_run_sent(&sent), "opening the tab runs nothing");
}

/// The kinds whose chip the tree draws on the row named `row`, in the order the tree lists kinds:
/// a chip is painted as its kind glyph and a count, and nothing else.
fn chips_on(app: &mut App, ctx: &egui::Context, row: &str) -> Vec<&'static str> {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_panels(ui));
    let shapes = output.shapes.clone();
    output.drop_without_applying_deltas();
    let line = shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if name_of(text.galley.text()) == row => {
                Some(clipped.shape.visual_bounding_rect())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{row} is drawn"));
    [icons::TABLE, icons::EYE, icons::TERMINAL, icons::FUNCTION]
        .into_iter()
        .filter(|glyph| {
            shapes.iter().any(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    let count = text.galley.text().strip_prefix(glyph).unwrap_or_default();
                    let rect = clipped.shape.visual_bounding_rect();
                    !count.is_empty()
                        && count.bytes().all(|byte| byte.is_ascii_digit())
                        && rect.center().y > line.top()
                        && rect.center().y < line.bottom()
                }
                _ => false,
            })
        })
        .collect()
}

// the view is one choice for the app: a tree that keeps drawing its old view after the choice, or a
// second connection that keeps it too, shows the user two trees that disagree about kinds.
#[test]
fn choosing_filtered_view_in_a_tree_menu_saves_it_and_switches_every_tree() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, events_shop) = open_connection(
        &mut app,
        &workers,
        profile(Some(41), "", "shop", Environment::Test, false),
    );
    let (sent_ops, events_ops) = open_connection(
        &mut app,
        &workers,
        profile(Some(42), "", "ops", Environment::Test, false),
    );
    let ctx = egui::Context::default();
    // a database opens with an animation, and egui clips a body that is still animating to the
    // height it had the frame before; the test has no reason to sit out that animation
    ctx.global_style_mut(|style| style.animation_time = 0.0);

    frame(&mut app, &ctx, Vec::new());
    answer_tree(&mut app, &sent_shop, &events_shop, vec![item("Sales")]);
    answer_tree(&mut app, &sent_ops, &events_ops, vec![item("Reporting")]);
    for (database, schema, table, view, sent, events) in [
        (
            "Sales",
            "dbo",
            "orders",
            "all_orders",
            &sent_shop,
            &events_shop,
        ),
        (
            "Reporting",
            "staging",
            "invoices",
            "all_invoices",
            &sent_ops,
            &events_ops,
        ),
    ] {
        frame(&mut app, &ctx, Vec::new());
        let at = text_center(&ctx, |ui| app.show_panels(ui), database);
        frame(&mut app, &ctx, press_and_release(at));
        answer_contents(
            &mut app,
            sent,
            events,
            &[
                (schema, table, ObjectKind::Table),
                (schema, view, ObjectKind::View),
            ],
        );
        frame(&mut app, &ctx, Vec::new());
        let at = text_center(&ctx, |ui| app.show_panels(ui), schema);
        frame(&mut app, &ctx, press_and_release(at));
    }
    let drawn = settled(&mut app, &ctx);
    assert!(
        names(&drawn, "Tables1") && names(&drawn, "Views1"),
        "both trees draw the grouped view, one chip row per open database: {drawn:?}"
    );

    let row = text_center(&ctx, |ui| app.show_panels(ui), "orders");
    frame(&mut app, &ctx, right_click_in(row));
    let drawn = frame(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, "View options"),
        "a table row offers the view choice: {drawn:?}"
    );
    let options = text_center(&ctx, |ui| app.show_panels(ui), "View options");
    frame(&mut app, &ctx, press_and_release(options));
    let drawn = frame(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, "Grouped view") && names(&drawn, "Filtered view"),
        "its submenu lists both views: {drawn:?}"
    );
    let filtered = text_center(&ctx, |ui| app.show_panels(ui), "Filtered view");
    frame(&mut app, &ctx, press_and_release(filtered));

    assert_eq!(
        store(&app).tree_view().expect("the view reads back"),
        TreeView::Filtered,
        "the choice is saved"
    );
    let drawn = settled(&mut app, &ctx);
    assert!(
        !names(&drawn, "Tables1"),
        "the chip rows of the grouped view are gone: {drawn:?}"
    );
    assert_eq!(
        chips_on(&mut app, &ctx, "dbo"),
        [icons::TABLE, icons::EYE],
        "the schema of the connection the choice was made on lights kinds per row"
    );
    assert_eq!(
        chips_on(&mut app, &ctx, "staging"),
        [icons::TABLE, icons::EYE],
        "and so does the schema of the other connection, in the same frames"
    );
}
