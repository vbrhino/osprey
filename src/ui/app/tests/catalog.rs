use super::*;
use crate::db::catalog::{MatchIn, ObjectKind, SearchHit};
use crate::ui::icons;
use crate::ui::palette::PaletteAction;

/// A stored procedure of the catalog, which has no columns.
fn procedure(schema: &str, name: &str) -> CatalogObject {
    CatalogObject {
        schema: schema.to_owned(),
        name: name.to_owned(),
        kind: ObjectKind::Procedure,
        columns: Vec::new(),
    }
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
pub(super) fn ctrl_p() -> egui::Event {
    key(egui::Key::P, egui::Modifiers::COMMAND)
}

/// Types `text` one character at a time, the way a keyboard does.
pub(super) fn typed(text: &str) -> Vec<egui::Event> {
    text.chars()
        .map(|letter| egui::Event::Text(letter.to_string()))
        .collect()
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
        "SQL \u{2014} Cmd/Ctrl+Enter or Run",
    )
}

/// Where the tree draws `label`: a branch that was just opened is only laid out a frame later,
/// so the search runs over the frames it may need. The tree draws a kind glyph in front of the
/// names of its rows, and a test names a row by its name.
fn tree_text(app: &mut App, ctx: &egui::Context, label: &str) -> egui::Pos2 {
    for _ in 0..4 {
        let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_panels(ui));
        let found = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == label || name_of(text.galley.text()) == label =>
                {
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
fn shown_in_red(app: &mut App, text: &str) -> bool {
    let color = egui::Visuals::light().error_fg_color;
    colored(|ui| app.show_status(ui)).contains(&(text.to_owned(), color))
}

// the catalog is one query over every object of a database: asking again while the answer is on
// its way, or on every switch back to a database already read, pays for it twice, and never asking
// leaves completion and quick search with nothing to offer.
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

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        sent.try_recv().is_err(),
        "the ask already on its way is not sent a second time"
    );

    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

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

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        sent.try_recv().is_err(),
        "the database it came back to is still cached"
    );
}

// a catalog the DB thread could not read is reported as a database this connection cannot read:
// without putting the ask back on the table, completion stays empty for that database until the
// app restarts. Only the failure of that database itself does: a failed `Use database` of another
// one would have the objects read twice.
#[test]
fn a_catalog_the_worker_cannot_read_is_asked_for_again() {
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

    events
        .send(Event::UseFailed {
            database: "sandbox".to_owned(),
            message: "cannot open sandbox".to_owned(),
        })
        .unwrap();
    app.drain_events();

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        sent.try_recv().is_err(),
        "a failure of another database leaves the ask on its way"
    );

    events
        .send(Event::UseFailed {
            database: "reporting".to_owned(),
            message: "permission denied".to_owned(),
        })
        .unwrap();
    app.drain_events();

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        matches!(
            sent.try_recv(),
            Ok(Command::LoadCatalog { database }) if database == "reporting"
        ),
        "the read that failed is asked for again"
    );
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
        !names(&drawn, &format!("{} dbo.Orders", icons::TABLE)),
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
    assert!(
        names(&drawn, &format!("{} dbo.Orders", icons::TABLE)),
        "{drawn:?}"
    );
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
    assert!(
        names(&drawn, &format!("{} dbo.Orders", icons::TABLE)),
        "{drawn:?}"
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
        app.tabs.active().editor.text,
        "SELECT TOP (1000) * FROM [reporting].[dbo].[Orders];"
    );
    let (sql, allow_write) = sent_execute(&sent);
    assert_eq!(
        sql,
        app.tabs.active().editor.text,
        "and runs what it put there"
    );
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
// always lands at the end buries it in a statement the user was writing in the middle of, and a
// byte index taken for a character index lands it beside a letter with an accent.
#[test]
fn a_name_from_the_search_lands_where_the_editor_cursor_stood() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(&mut app, &events, "reporting", vec![table("dbo", "Orders")]);

    let ctx = egui::Context::default();
    editor_and_search(&mut app, &ctx, Vec::new());
    let at = editor_text(&mut app, &ctx);
    editor_and_search(&mut app, &ctx, click_in(at));
    editor_and_search(&mut app, &ctx, typed("SELECT 'ä' FROM  WHERE 1=1"));
    let back = (0..10)
        .map(|_| key(egui::Key::ArrowLeft, egui::Modifiers::NONE))
        .collect();
    editor_and_search(&mut app, &ctx, back);
    search_shown(&mut app, &ctx, "ord");
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::CTRL)],
    );

    assert_eq!(
        app.tabs.active().editor.text,
        "SELECT 'ä' FROM [dbo].[Orders] WHERE 1=1"
    );
}

// egui holds no cursor for a buffer that was just replaced, and the name then goes at its end:
// landing it at index 0, or where the old buffer's cursor stood, cuts the script that is on screen.
#[test]
fn a_name_from_the_search_lands_at_the_end_of_a_replaced_buffer() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![table("dbo", "Orders"), procedure("dbo", "total")],
    );

    app.go_to_definition(None, "total");
    let (request_id, _, _, _) = sent_definition(&sent);
    events
        .send(Event::Definition {
            request_id,
            text: "CREATE PROCEDURE dbo.total AS SELECT 1".to_owned(),
        })
        .unwrap();
    app.drain_events();

    let ctx = egui::Context::default();
    editor_and_search(&mut app, &ctx, Vec::new());
    search_shown(&mut app, &ctx, "ord");
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(egui::Key::Enter, egui::Modifiers::CTRL)],
    );

    assert_eq!(
        app.tabs.active().editor.text,
        "CREATE PROCEDURE dbo.total AS SELECT 1[dbo].[Orders]"
    );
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

    app.go_to_definition(Some("dbo"), "Orders");
    assert!(
        sent.try_recv().is_err(),
        "a schema the identifier names restricts the search to it"
    );
    assert!(shown_in_red(&mut app, "not found: Orders"));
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
    assert!(shown_in_red(&mut app, "not found: Invoices"));
}

// the answer belongs to the question the app last asked: an answer of a replaced question would
// open a tab for a source the user stopped looking for, next to the one they are reading.
#[test]
fn a_definition_answer_opens_its_tab_and_a_stale_one_does_not() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![procedure("dbo", "total")],
    );
    app.tabs.active().editor.text = "SELECT 1".to_owned();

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
    assert_eq!(
        app.tabs.saved(),
        [SavedTab {
            title: "Query 1".to_owned(),
            sql: "SELECT 1".to_owned(),
            profile_id: Some(APP_PROFILE),
        }],
        "the answer of a replaced question is dropped"
    );

    events
        .send(Event::Definition {
            request_id: second,
            text: "CREATE PROCEDURE dbo.total AS SELECT 1".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        app.tabs.active().editor.text,
        "CREATE PROCEDURE dbo.total AS SELECT 1"
    );
}

// a failure of a question the app replaced must not be painted over the source that did load:
// the red line would say the source on screen failed.
#[test]
fn a_stale_failure_leaves_a_loaded_source_alone() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    seed(
        &mut app,
        &events,
        "reporting",
        vec![procedure("dbo", "total")],
    );

    app.go_to_definition(None, "total");
    let (stale, _, _, _) = sent_definition(&sent);
    app.go_to_definition(None, "total");
    let (current, _, _, _) = sent_definition(&sent);

    events
        .send(Event::Definition {
            request_id: current,
            text: "CREATE PROCEDURE dbo.total AS SELECT 1".to_owned(),
        })
        .unwrap();
    app.drain_events();
    events
        .send(Event::DefinitionFailed {
            request_id: stale,
            message: "permission denied".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert!(
        !shown_in_red(&mut app, "permission denied"),
        "the failure of the replaced question is dropped"
    );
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
    assert!(shown_in_red(&mut app, "permission denied"));

    app.go_to_definition(None, "total");
    let (second, _, _, _) = sent_definition(&sent);
    events
        .send(Event::Definition {
            request_id: second,
            text: "CREATE PROCEDURE dbo.total AS SELECT 1".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        !shown_in_red(&mut app, "permission denied"),
        "the source that came after retires the failure before it"
    );

    events.send(Event::Disconnected).unwrap();
    app.drain_events();
    assert!(
        !shown_in_red(&mut app, "permission denied"),
        "a closed connection retires the reason of the one it closed"
    );
}

// the tree's Confirm writes names the database it was clicked on, which need not be the one
// queries run in: writing it under the current database moves a setting between databases.
#[test]
fn the_tree_writes_confirm_writes_for_the_database_it_names() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::SetConfirmWrites {
            database: "reporting".to_owned(),
            on: true,
        },
    );

    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, "reporting")
            .unwrap(),
        Some(true),
        "the database the tree named has the setting"
    );
    assert_eq!(
        store(&app).confirm_writes(APP_PROFILE, "master").unwrap(),
        None,
        "the database queries run in keeps its own"
    );
    assert!(
        !app.confirm_writes_on(APP_PROFILE),
        "and the bar above the connection stays off"
    );
    assert_eq!(
        link_mut(&mut app).confirm_writes.get("reporting"),
        Some(&true),
        "the menu of that database opens checked, so the next click turns it off"
    );

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::SetConfirmWrites {
            database: "reporting".to_owned(),
            on: false,
        },
    );
    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, "reporting")
            .unwrap(),
        Some(false),
        "the same entry turns it over again"
    );
    assert_eq!(
        link_mut(&mut app).confirm_writes.get("reporting"),
        Some(&false)
    );

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::SetConfirmWrites {
            database: "master".to_owned(),
            on: true,
        },
    );
    assert!(
        app.confirm_writes_on(APP_PROFILE),
        "the tree toggling the database queries run in moves the bar"
    );
    assert_eq!(link_mut(&mut app).confirm_writes.get("master"), Some(&true));
}

// the check in the tree's menu is the stored setting of that database: without reading them when
// the tree lists the databases, every menu opens unchecked and the user sets a setting twice.
#[test]
fn the_tree_shows_the_stored_confirm_writes_of_every_database() {
    let (mut app, sent, events) = app_on_test_channels();
    store(&app)
        .set_confirm_writes(APP_PROFILE, "reporting", true)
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
        link_mut(&mut app).confirm_writes.get("reporting"),
        Some(&true),
        "the database the store has a setting for is checked"
    );
    assert_eq!(
        link_mut(&mut app).confirm_writes.get("master"),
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

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::ScriptDefinition {
            database: "reporting".to_owned(),
            schema: "sales".to_owned(),
            name: "Orders".to_owned(),
        },
    );

    let (_, database, schema, object) = sent_definition(&sent);
    assert_eq!(
        (database.as_str(), schema.as_str(), object.as_str()),
        ("reporting", "sales", "Orders")
    );
}

// a database's menu is where its setting is turned over, and the entry carries the database it was
// clicked on: writing it under the database queries run in moves a setting between databases, and
// an entry that always emits `on: true` can never turn one off.
#[test]
fn a_tree_database_menu_turns_confirm_writes_of_its_database() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();
    answer(&mut app, &sent, &events, vec![item("reporting")]);

    let ctx = egui::Context::default();
    let header = tree_text(&mut app, &ctx, "reporting");
    frame_of(|ui| app.show_panels(ui), &ctx, right_click_in(header));
    let drawn = frame_of(|ui| app.show_panels(ui), &ctx, Vec::new());
    assert!(names(&drawn, "Use database"), "{drawn:?}");

    let entry = text_center(&ctx, |ui| app.show_panels(ui), "Confirm writes");
    frame_of(|ui| app.show_panels(ui), &ctx, click_in(entry));

    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, "reporting")
            .unwrap(),
        Some(true),
        "the database whose menu was opened, not the one queries run in"
    );
    assert_eq!(
        store(&app).confirm_writes(APP_PROFILE, "master").unwrap(),
        None
    );
    assert!(!app.confirm_writes_on(APP_PROFILE), "the bar stays off");

    let header = tree_text(&mut app, &ctx, "reporting");
    frame_of(|ui| app.show_panels(ui), &ctx, right_click_in(header));
    let entry = text_center(&ctx, |ui| app.show_panels(ui), "Confirm writes");
    frame_of(|ui| app.show_panels(ui), &ctx, click_in(entry));

    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, "reporting")
            .unwrap(),
        Some(false),
        "the menu opened on a checked entry turns it off"
    );
    assert_eq!(
        link_mut(&mut app).confirm_writes.get("reporting"),
        Some(&false),
        "and the tree shows what the store now holds"
    );
}

// Script definition is the tree's only way to an object's source, on a leaf as on a branch, and
// the entry carries the database, schema and name of the row it was clicked on: get one of them
// from elsewhere and the source asked for is another object's.
#[test]
fn a_tree_object_menu_asks_for_the_source_of_its_row() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .unwrap();
    app.drain_events();
    answer(&mut app, &sent, &events, vec![item("reporting")]);

    let ctx = egui::Context::default();
    // a branch opens with an animation, and egui only lets a row be clicked once it is fully
    // revealed; the test has no reason to sit out that animation
    ctx.global_style_mut(|style| style.animation_time = 0.0);
    expand(&mut app, &ctx, "reporting");
    answer_contents(
        &mut app,
        &sent,
        &events,
        &[
            ("dbo", "Orders", ObjectKind::Table),
            ("dbo", "total", ObjectKind::Procedure),
        ],
    );
    expand(&mut app, &ctx, "dbo");
    // the grouped view lists the kinds its chips light: procedures are in the list once their chip
    // is lit. The panel is too narrow to reach that chip by hand here; the chips are the subject of
    // their own tests.
    app.tree_kinds = [true, true, true, false];

    for row in ["total", "Orders"] {
        let object = tree_text(&mut app, &ctx, row);
        frame_of(|ui| app.show_panels(ui), &ctx, right_click_in(object));
        let entry = text_center(&ctx, |ui| app.show_panels(ui), "Script definition");
        frame_of(|ui| app.show_panels(ui), &ctx, click_in(entry));

        let (_, database, schema, name) = sent_definition(&sent);
        assert_eq!(
            (database.as_str(), schema.as_str()),
            ("reporting", "dbo"),
            "{row} is asked for in the database and schema the tree shows it in"
        );
        assert_eq!(name, row, "{row} is the object asked for");
    }
}

/// The `Search` the app sent: its request id, database and term.
fn sent_search(sent: &Receiver<Command>) -> (u64, String, String) {
    match sent.try_recv() {
        Ok(Command::Search {
            request_id,
            database,
            term,
        }) => (request_id, database, term),
        Ok(_) => panic!("a search sends Command::Search"),
        Err(_) => panic!("the app sent no search"),
    }
}

/// An empty answer of `database` to the search `request_id`.
fn no_hits(request_id: u64, database: &str) -> Event {
    Event::SearchHits {
        request_id,
        database: database.to_owned(),
        hits: Vec::new(),
    }
}

// The databases are searched one after the other, each answer asking for the next, and a cancel
// leaves the rest unasked: sending all at once cannot be stopped, and ignoring the cancel keeps
// scanning every database after the user gave up.
#[test]
fn the_everywhere_search_asks_database_by_database_and_a_cancel_stops_the_rest() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    let asked = link_mut(&mut app)
        .tree
        .explorer_mut()
        .and_then(|tree| tree.request(Node::Databases));
    let Some(Command::Explore { request_id, .. }) = asked else {
        panic!("the tree asks for the databases");
    };
    link_mut(&mut app).tree.apply(&Event::Explored {
        request_id,
        node: Node::Databases,
        items: ["a", "b", "c"]
            .map(|name| Item {
                name: name.to_owned(),
                detail: String::new(),
            })
            .to_vec(),
    });
    while sent.try_recv().is_ok() {}

    app.start_everywhere("needle", true);
    let (id, database, term) = sent_search(&sent);
    assert_eq!((database.as_str(), term.as_str()), ("a", "needle"));
    assert!(
        sent.try_recv().is_err(),
        "only one database is asked at a time"
    );

    events.send(no_hits(id, "a")).unwrap();
    app.drain_events();
    let (_, database, _) = sent_search(&sent);
    assert_eq!(database, "b");

    app.cancel_everywhere();
    events.send(no_hits(id, "b")).unwrap();
    app.drain_events();
    assert!(sent.try_recv().is_err(), "c is not asked after a cancel");
}

/// A hit of the everywhere search on a procedure of `database`, matched in its source.
fn source_hit(database: &str, object: &str) -> SearchHit {
    SearchHit {
        database: database.to_owned(),
        schema: "dbo".to_owned(),
        object: object.to_owned(),
        kind: ObjectKind::Procedure,
        matched: MatchIn::Source,
        column: String::new(),
    }
}

/// The row the palette draws for [`source_hit`].
fn source_row(database: &str, object: &str) -> String {
    format!(
        "{} {database}.dbo.{object}  \u{b7}  procedure  \u{b7}  source",
        icons::TERMINAL
    )
}

/// Lists `names` as the databases of the tree of the connection on screen.
fn list_databases(app: &mut App, names: &[&str]) {
    let Some(Command::Explore { request_id, .. }) = link_mut(app)
        .tree
        .explorer_mut()
        .and_then(|tree| tree.request(Node::Databases))
    else {
        panic!("the tree asks for the databases");
    };
    link_mut(app).tree.apply(&Event::Explored {
        request_id,
        node: Node::Databases,
        items: names
            .iter()
            .map(|name| Item {
                name: (*name).to_owned(),
                detail: String::new(),
            })
            .collect(),
    });
}

// Hits of every database reach the palette as each answers (none cleared by the next database), a
// database that fails is told and the search goes on, the answer of a cancelled search is dropped
// even once a newer one runs, and the run ends after the last database.
#[test]
fn everywhere_hits_stream_in_a_failure_is_told_and_a_stale_answer_is_dropped() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    list_databases(&mut app, &["a", "b", "c"]);
    while sent.try_recv().is_ok() {}
    let ctx = egui::Context::default();
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        )],
    );

    app.start_everywhere("needle", true);
    let (stale, _, _) = sent_search(&sent);
    app.cancel_everywhere();
    app.start_everywhere("needle", true);
    let (id, database, _) = sent_search(&sent);
    assert_eq!(database, "a");
    assert_ne!(id, stale);

    events.send(no_hits(stale, "a")).unwrap();
    app.drain_events();
    assert!(
        sent.try_recv().is_err(),
        "the answer of a cancelled search asks nothing"
    );

    events
        .send(Event::SearchHits {
            request_id: id,
            database: "a".to_owned(),
            hits: vec![source_hit("a", "p1")],
        })
        .unwrap();
    events
        .send(Event::SearchFailed {
            request_id: id,
            database: "b".to_owned(),
            message: "denied".to_owned(),
        })
        .unwrap();
    events
        .send(Event::SearchHits {
            request_id: id,
            database: "c".to_owned(),
            hits: vec![source_hit("c", "p3")],
        })
        .unwrap();
    app.drain_events();
    let (_, second, _) = sent_search(&sent);
    let (_, third, _) = sent_search(&sent);
    assert_eq!((second.as_str(), third.as_str()), ("b", "c"));
    assert!(
        sent.try_recv().is_err(),
        "nothing is asked after the last database"
    );

    let drawn = frame_of(|ui| app.show_search(ui), &ctx, Vec::new());
    assert!(names(&drawn, &source_row("a", "p1")), "{drawn:?}");
    assert!(names(&drawn, &source_row("c", "p3")), "{drawn:?}");
    assert!(drawn.iter().any(|row| row == "b: denied"), "{drawn:?}");
    assert!(
        !drawn.iter().any(|row| row.starts_with("Searching")),
        "{drawn:?}"
    );
}

// Without "All databases" only the database the tab runs in is searched, and ticking it before the
// tree listed anything says so instead of searching one database in silence.
#[test]
fn everywhere_scope_is_the_current_database_unless_all_are_listed() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    list_databases(&mut app, &["a", "b"]);
    while sent.try_recv().is_ok() {}

    app.start_everywhere("x", false);
    let (_, database, _) = sent_search(&sent);
    assert_eq!(database, "reporting");

    app.cancel_everywhere();
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    let ctx = egui::Context::default();
    frame_of(
        |ui| app.show_search(ui),
        &ctx,
        vec![key(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        )],
    );
    app.start_everywhere("x", true);
    let (_, database, _) = sent_search(&sent);
    assert_eq!(database, "reporting");
    let drawn = frame_of(|ui| app.show_search(ui), &ctx, Vec::new());
    assert!(
        drawn
            .iter()
            .any(|row| row.starts_with("databases not listed")),
        "{drawn:?}"
    );
}

// Opening a hit asks for the definition on the connection the search ran on, in the hit's database,
// even when the search was cancelled by that very choice; the source then opens at the first match.
#[test]
fn opening_a_hit_asks_for_its_definition_and_stops_the_search() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    list_databases(&mut app, &["a", "b"]);
    while sent.try_recv().is_ok() {}
    app.start_everywhere("NEEDLE", true);
    let _ = sent_search(&sent);

    app.apply_palette_action(PaletteAction::OpenHit {
        database: "a".to_owned(),
        schema: "dbo".to_owned(),
        name: "p1".to_owned(),
        term: "NEEDLE".to_owned(),
    });
    let (request_id, database, schema, object) = sent_definition(&sent);
    assert_eq!(
        (database.as_str(), schema.as_str(), object.as_str()),
        ("a", "dbo", "p1")
    );
    assert!(app.everywhere.is_none(), "choosing a hit ends the search");
    assert_eq!(app.definition_find.as_deref(), Some("NEEDLE"));

    events
        .send(Event::Definition {
            request_id,
            text: "SELECT 'é needle'".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.definition_find, None);
    let editor = &app.tabs.active().editor;
    assert_eq!(editor.text, "SELECT 'é needle'");
    assert_eq!(editor.revealing(), Some(10), "the cursor goes to the match");
}

// The match is found whatever its case, at its first occurrence, counted in characters; an absent
// or empty term has no place, so the cursor stays where a plain definition leaves it.
#[test]
fn the_match_is_the_first_occurrence_ignoring_case() {
    use crate::ui::app::panels::find_ignoring_case;

    assert_eq!(
        find_ignoring_case("é SELECT Needle needle", "NEEDLE"),
        Some(9)
    );
    assert_eq!(find_ignoring_case("SELECT 1", "needle"), None);
    assert_eq!(find_ignoring_case("SELECT 1", ""), None);
}

// A script names the database the tree named, not the one queries run in, and opens in a tab of
// its own: writing it into the buffer the user was typing in loses that buffer.
#[test]
fn a_tree_script_as_opens_a_tab_naming_the_tree_database() {
    use crate::sql::script_as::{ScriptAs, ScriptColumn, ScriptSubject};

    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    app.tabs.active().editor.set_text("SELECT 1".to_owned());
    let tabs = app.tabs.ids().count();

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::ScriptAs {
            database: "reporting".to_owned(),
            schema: "sales".to_owned(),
            name: "Orders".to_owned(),
            kind: ScriptAs::Select,
        },
    );
    let Ok(Command::ScriptSubject {
        request_id,
        database,
        ..
    }) = sent.try_recv()
    else {
        panic!("a script asks for what it is generated from");
    };
    assert_eq!(database, "reporting");
    events
        .send(Event::ScriptSubject {
            request_id,
            subject: Box::new(ScriptSubject::Table {
                schema: "sales".to_owned(),
                name: "Orders".to_owned(),
                is_table: true,
                columns: vec![ScriptColumn {
                    name: "id".to_owned(),
                    type_name: "int".to_owned(),
                    ..ScriptColumn::default()
                }],
                primary_key: None,
                foreign_keys: Vec::new(),
            }),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(app.tabs.ids().count(), tabs + 1);
    assert_eq!(app.tabs.active().title, "SELECT Orders");
    assert_eq!(
        app.tabs.active().editor.text,
        "SELECT [id]\nFROM [reporting].[sales].[Orders];"
    );
}

// A failed script must reach the user, and an answer to a request since replaced must not open a
// tab: both share the id counter of the definition flow.
#[test]
fn a_failed_or_stale_script_answer_opens_no_tab() {
    use crate::sql::script_as::ScriptAs;

    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "master");
    let tabs = app.tabs.ids().count();
    let ask = |app: &mut App| {
        app.apply_explorer_action(
            APP_PROFILE,
            ExplorerAction::ScriptAs {
                database: "reporting".to_owned(),
                schema: "sales".to_owned(),
                name: "Orders".to_owned(),
                kind: ScriptAs::Select,
            },
        );
    };

    ask(&mut app);
    ask(&mut app);
    let ids: Vec<u64> = sent
        .try_iter()
        .filter_map(|command| match command {
            Command::ScriptSubject { request_id, .. } => Some(request_id),
            _ => None,
        })
        .collect();
    events
        .send(Event::ScriptSubjectFailed {
            request_id: ids[0],
            message: "stale".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        app.definition_error, None,
        "the replaced request is dropped"
    );

    events
        .send(Event::ScriptSubjectFailed {
            request_id: ids[1],
            message: "not found: [sales].[Orders]".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        app.definition_error.as_deref(),
        Some("not found: [sales].[Orders]")
    );
    assert_eq!(app.tabs.ids().count(), tabs);
}
