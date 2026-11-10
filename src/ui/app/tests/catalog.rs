use super::*;
use crate::db::catalog::{CatalogObject, ObjectKind};

/// A table of the catalog, with the column completion would offer.
fn table(schema: &str, name: &str) -> CatalogObject {
    CatalogObject {
        schema: schema.to_owned(),
        name: name.to_owned(),
        kind: ObjectKind::Table,
        columns: vec![Item {
            name: "id".to_owned(),
            detail: "int".to_owned(),
        }],
    }
}

/// A stored procedure of the catalog, which has no columns.
fn procedure(schema: &str, name: &str) -> CatalogObject {
    CatalogObject {
        schema: schema.to_owned(),
        name: name.to_owned(),
        kind: ObjectKind::Procedure,
        columns: Vec::new(),
    }
}

/// Hands the app the objects the DB thread read for `database`.
fn seed(app: &mut App, events: &Sender<Event>, database: &str, objects: Vec<CatalogObject>) {
    events
        .send(Event::Catalog {
            database: database.to_owned(),
            objects,
        })
        .unwrap();
    app.drain_events();
}

/// A key press.
fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// Ctrl+P, the shortcut that opens the quick search.
fn ctrl_p() -> egui::Event {
    key(egui::Key::P, egui::Modifiers::CTRL)
}

/// Types `text` one character at a time, the way a keyboard does.
fn typed(text: &str) -> Vec<egui::Event> {
    text.chars()
        .map(|letter| egui::Event::Text(letter.to_string()))
        .collect()
}

/// A move and a press and release at `pos`: one click on whatever is drawn there.
fn click_in(pos: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            pressed: true,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos,
            pressed: false,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

/// A press of the secondary button at `pos`: the way a context menu opens.
fn right_click_in(pos: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            pressed: true,
            button: egui::PointerButton::Secondary,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos,
            pressed: false,
            button: egui::PointerButton::Secondary,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

/// Opens the quick search with Ctrl+P and types `query` into it; the text of the frame that
/// shows what matched.
fn search_shown(app: &mut App, ctx: &egui::Context, query: &str) -> Vec<String> {
    frame_of(|ui| app.show_search(ui), ctx, vec![ctrl_p()]);
    frame_of(|ui| app.show_search(ui), ctx, typed(query));
    frame_of(|ui| app.show_search(ui), ctx, Vec::new())
}

/// One frame of the editor with the quick search over it, as the window draws them.
fn editor_and_search(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
    frame_of(
        |ui| {
            app.show_editor(ui);
            app.show_search(ui);
        },
        ctx,
        events,
    )
}

/// Where the editor's text can be clicked: the hint it shows while it is empty is painted in it.
fn editor_text(app: &mut App, ctx: &egui::Context) -> egui::Pos2 {
    text_center(
        ctx,
        |ui| {
            app.show_editor(ui);
        },
        "SQL \u{2014} Ctrl+Enter or Run",
    )
}

/// Where the tree draws `label`: a branch that was just opened is only laid out a frame later,
/// so the search runs over the frames it may need.
fn tree_text(app: &mut App, ctx: &egui::Context, label: &str) -> egui::Pos2 {
    for _ in 0..4 {
        let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_panels(ui));
        let found = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(clipped.shape.visual_bounding_rect().center())
                }
                _ => None,
            });
        output.drop_without_applying_deltas();
        if let Some(center) = found {
            return center;
        }
    }
    panic!("{label} is drawn in the tree")
}

/// Clicks the header `label` of the tree open.
fn expand(app: &mut App, ctx: &egui::Context, label: &str) {
    let header = tree_text(app, ctx, label);
    frame(app, ctx, press_and_release(header));
}

/// Answers the node the tree just asked for with `items`.
fn answer(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>, items: Vec<Item>) {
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

/// The `Definition` the app sent: its request id and the object it names.
fn sent_definition(sent: &Receiver<Command>) -> (u64, String, String, String) {
    match sent.try_recv() {
        Ok(Command::Definition {
            request_id,
            database,
            schema,
            object,
        }) => (request_id, database, schema, object),
        Ok(_) => panic!("a definition sends Command::Definition"),
        Err(_) => panic!("the app sent no definition"),
    }
}

/// Whether the status line shows `text` in the colour of a failure.
fn shown_in_red(app: &App, text: &str) -> bool {
    let color = egui::Visuals::light().error_fg_color;
    colored(|ui| app.show_status(ui)).contains(&(text.to_owned(), color))
}

// the catalog is one query over every object of a database: asking again on every switch pays
// for it on every menu of the tree, and never asking leaves completion with nothing to offer.
#[test]
fn a_context_change_asks_for_the_catalog_once_per_database() {
    let (mut app, sent, events) = app_on_test_channels();

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    let Command::LoadCatalog { database } = sent.try_recv().expect("the new database is read")
    else {
        panic!("a context change asks for the catalog");
    };
    assert_eq!(database, "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        sent.try_recv().is_err(),
        "the database it came back to is still cached"
    );

    events
        .send(Event::ContextChanged(test_key("sandbox")))
        .unwrap();
    app.drain_events();
    let Command::LoadCatalog { database } = sent
        .try_recv()
        .expect("another database has its own objects")
    else {
        panic!("a context change asks for the catalog");
    };
    assert_eq!(database, "sandbox", "the ask names the new database");
}

// an answer belongs to the database it names, not to the one queries run in now: a switch that
// came between the ask and the answer would file another database's objects under the current one.
#[test]
fn a_catalog_answer_belongs_to_the_database_it_names() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    let ctx = egui::Context::default();
    let drawn = search_shown(&mut app, &ctx, "ord");
    assert!(
        !names(&drawn, "▦ dbo.Orders"),
        "the objects of another database are not searched: {drawn:?}"
    );

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        sent.try_recv().is_err(),
        "the answer that came in is the cache of that database"
    );
    let drawn = search_shown(&mut app, &ctx, "ord");
    assert!(names(&drawn, "▦ dbo.Orders"), "{drawn:?}");
}

// Ctrl+P is the only way to the search, and the search is only worth opening over the objects of
// the database queries run in: without either the user types table names by hand.
#[test]
fn ctrl_p_opens_the_search_over_the_objects_of_the_current_database() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    let ctx = egui::Context::default();
    let drawn = search_shown(&mut app, &ctx, "ord");
    assert!(names(&drawn, "▦ dbo.Orders"), "{drawn:?}");
    assert!(
        !names(&drawn, "▦ dbo.Invoices"),
        "an object of another database is not offered"
    );
}

// completion works from the same cache: handing the editor an empty list leaves the popup shut
// over a typed table name, whatever the server holds.
#[test]
fn typing_in_the_editor_completes_from_the_objects_of_the_current_database() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    let ctx = egui::Context::default();
    editor_and_search(&mut app, &ctx, Vec::new());
    let at = editor_text(&mut app, &ctx);
    editor_and_search(&mut app, &ctx, click_in(at));
    editor_and_search(&mut app, &ctx, typed("SELECT * FROM ord"));
    let drawn = editor_and_search(&mut app, &ctx, Vec::new());

    assert!(names(&drawn, "dbo.Orders"), "{drawn:?}");
}

// Enter on a table reads its first rows and leaves that script in the editor, because the editor
// is what the log and the result are shown under.
#[test]
fn the_search_reads_the_first_rows_of_the_object_it_picked() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    let ctx = egui::Context::default();
    search_shown(&mut app, &ctx, "ord");
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
    );

    assert_eq!(
        app.editor.text,
        "SELECT TOP (1000) * FROM [reporting].[dbo].[Orders];"
    );
    let (sql, allow_write) = sent_execute(&sent);
    assert_eq!(sql, app.editor.text, "and runs what it put there");
    assert!(!allow_write, "reading the first rows is not a write");
}

// Enter on an object that cannot be read asks for its source: a procedure has no rows to read,
// and a search that answers nothing there leaves the user with the source they came for unseen.
#[test]
fn the_search_asks_for_the_source_of_an_object_it_cannot_read() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![procedure("dbo", "total")],
    );

    let ctx = egui::Context::default();
    search_shown(&mut app, &ctx, "total");
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
    );

    let (request_id, database, schema, object) = sent_definition(&sent);
    assert_eq!(
        (database.as_str(), schema.as_str(), object.as_str()),
        ("reporting", "dbo", "total"),
        "the source is asked for in the database the objects came from"
    );
    assert_eq!(request_id, 1, "the first question carries the first id");
}

// Ctrl+Enter puts the name where the cursor stood, not at the end of the buffer: a name that
// always lands at the end buries it in a statement the user was writing in the middle of.
#[test]
fn a_name_from_the_search_lands_where_the_editor_cursor_stood() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    let ctx = egui::Context::default();
    editor_and_search(&mut app, &ctx, Vec::new());
    let at = editor_text(&mut app, &ctx);
    editor_and_search(&mut app, &ctx, click_in(at));
    editor_and_search(&mut app, &ctx, typed("SELECT * FROM "));
    search_shown(&mut app, &ctx, "ord");
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::CTRL)],
    );

    assert_eq!(app.editor.text, "SELECT * FROM [dbo].[Orders]");
}

// the identifier under the cursor need not name its schema, and the server spells both parts as
// the catalog holds them: asking with what was typed asks for an object that is not there.
#[test]
fn go_to_definition_asks_for_the_object_the_catalog_holds() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![table("sales", "Orders"), table("dbo", "Invoices")],
    );

    app.go_to_definition(None, "orders");
    let (_, database, schema, object) = sent_definition(&sent);
    assert_eq!(
        (database.as_str(), schema.as_str(), object.as_str()),
        ("reporting", "sales", "Orders"),
        "the schema and the spelling come from the catalog"
    );

    app.go_to_definition(Some("SALES"), "Orders");
    let (_, _, schema, object) = sent_definition(&sent);
    assert_eq!(
        (schema.as_str(), object.as_str()),
        ("sales", "Orders"),
        "a schema the identifier names is matched without regard to case"
    );
}

// two schemas can hold one name: without `dbo` first, go-to-definition opens the copy the user
// never means.
#[test]
fn go_to_definition_takes_dbo_when_the_identifier_names_no_schema() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![table("sales", "Orders"), table("dbo", "Orders")],
    );

    app.go_to_definition(None, "Orders");
    let (_, _, schema, _) = sent_definition(&sent);
    assert_eq!(schema, "dbo");
}

// a name the catalog does not hold cannot be asked for: without saying so, the shortcut does
// nothing at all and the user keeps working in a file whose object nobody checked.
#[test]
fn a_name_the_catalog_does_not_hold_is_said_so_in_red() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    app.go_to_definition(None, "Invoices");

    assert!(
        sent.try_recv().is_err(),
        "nothing is asked for a name the catalog does not hold"
    );
    assert!(shown_in_red(&app, "not found: Invoices"));
}

// the answer belongs to the question the app last asked: an answer of a question the user
// replaced would put the source of another object in the buffer.
#[test]
fn a_definition_answer_replaces_the_buffer_and_a_stale_one_does_not() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![procedure("dbo", "total")],
    );

    app.go_to_definition(None, "total");
    let (first, _, _, _) = sent_definition(&sent);
    app.go_to_definition(None, "total");
    let (second, _, _, _) = sent_definition(&sent);

    events
        .send(Event::Definition {
            request_id: first,
            text: "the question that was replaced".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        app.editor.text.is_empty(),
        "the answer of a replaced question is dropped"
    );

    events
        .send(Event::Definition {
            request_id: second,
            text: "CREATE PROCEDURE dbo.total AS SELECT 1".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.editor.text, "CREATE PROCEDURE dbo.total AS SELECT 1");
    assert!(!shown_in_red(&app, "permission denied"));
}

// the server can refuse to read a source: without the reason on the status line, in red, the
// buffer simply stays as it was and nothing says why.
#[test]
fn a_definition_the_server_refuses_shows_in_red() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![procedure("dbo", "total")],
    );

    app.go_to_definition(None, "total");
    let (request_id, _, _, _) = sent_definition(&sent);
    events
        .send(Event::DefinitionFailed {
            request_id,
            message: "permission denied".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(shown_in_red(&app, "permission denied"));

    events.send(Event::Disconnected).unwrap();
    app.drain_events();
    assert!(
        !shown_in_red(&app, "permission denied"),
        "a closed connection retires the reason of the one it closed"
    );
}

// the tree's Confirm writes names the database it was clicked on, which need not be the one
// queries run in: writing it under the current database moves a setting between databases.
#[test]
fn the_tree_writes_confirm_writes_for_the_database_it_names() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.apply_explorer_action(ExplorerAction::SetConfirmWrites {
        database: "reporting".to_owned(),
        on: true,
    });

    assert_eq!(
        store(&app).confirm_writes(&test_key("reporting")).unwrap(),
        Some(true),
        "the database the tree named has the setting"
    );
    assert_eq!(
        store(&app).confirm_writes(&test_key("master")).unwrap(),
        None,
        "the database queries run in keeps its own"
    );
    assert!(
        !app.confirm_writes,
        "and the bar above the connection stays off"
    );

    app.apply_explorer_action(ExplorerAction::SetConfirmWrites {
        database: "master".to_owned(),
        on: true,
    });
    assert!(
        app.confirm_writes,
        "the tree toggling the database queries run in moves the bar"
    );
}

// the check in the tree's menu is the stored setting of that database: without reading them when
// the tree lists the databases, every menu opens unchecked and the user sets a setting twice.
#[test]
fn the_tree_shows_the_stored_confirm_writes_of_every_database() {
    let (mut app, sent, events) = app_on_test_channels();
    store(&app)
        .set_confirm_writes(&test_key("reporting"), true)
        .unwrap();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();
    let (request_id, node) = sent_explore(&sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("master"), item("reporting")],
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.confirm_writes_by_database.get("reporting"),
        Some(&true),
        "the database the store has a setting for is checked"
    );
    assert_eq!(
        app.confirm_writes_by_database.get("master"),
        Some(&false),
        "the one it has none for is not"
    );
}

// Script definition asks for the object in the database the tree names, which need not be the one
// queries run in: asking in the current database reads a same-named object somewhere else.
#[test]
fn a_tree_script_definition_asks_for_that_database_and_object() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.apply_explorer_action(ExplorerAction::ScriptDefinition {
        database: "reporting".to_owned(),
        schema: "sales".to_owned(),
        name: "Orders".to_owned(),
    });

    let (_, database, schema, object) = sent_definition(&sent);
    assert_eq!(
        (database.as_str(), schema.as_str(), object.as_str()),
        ("reporting", "sales", "Orders")
    );
}

// a database's menu is where its setting is turned over: without the entry, confirm-before-write
// is only reachable for the database queries happen to run in.
#[test]
fn a_tree_database_menu_offers_confirm_writes() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    app.drain_events();
    answer(&mut app, &sent, &events, vec![item("reporting")]);

    let ctx = egui::Context::default();
    let header = tree_text(&mut app, &ctx, "reporting");
    frame_of(|ui| app.show_panels(ui), &ctx, right_click_in(header));
    let drawn = frame_of(|ui| app.show_panels(ui), &ctx, Vec::new());
    assert!(names(&drawn, "Confirm writes"), "{drawn:?}");
    assert!(names(&drawn, "Use database"), "{drawn:?}");
}

// a procedure or function is a leaf of the tree: without a menu of its own there is no way to
// read the source of the object the user most often wants to read.
#[test]
fn a_tree_leaf_offers_its_source() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    app.drain_events();
    answer(&mut app, &sent, &events, vec![item("reporting")]);

    let ctx = egui::Context::default();
    expand(&mut app, &ctx, "reporting");
    answer(&mut app, &sent, &events, vec![item("dbo")]);
    expand(&mut app, &ctx, "dbo");
    expand(&mut app, &ctx, "Procedures");
    answer(&mut app, &sent, &events, vec![item("total")]);

    let leaf = tree_text(&mut app, &ctx, "total");
    frame_of(|ui| app.show_panels(ui), &ctx, right_click_in(leaf));
    let drawn = frame_of(|ui| app.show_panels(ui), &ctx, Vec::new());
    assert!(names(&drawn, "Script definition"), "{drawn:?}");
}
