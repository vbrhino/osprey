use rusqlite::params;

use super::*;

/// The table every test here opens: `dbo.Contract` of the database the test app runs in.
const TABLE: &str = "Contract";

/// Milliseconds in a day: how far back a test puts a recent row.
const DAY: i64 = 86_400_000;

/// Writes `name` of `schema` in `database` on `example.test` into the store's recent list, last
/// opened at `last_used`.
fn seeded(store: &Store, database: &str, schema: &str, name: &str, last_used: i64) {
    store
        .conn()
        .execute(
            "INSERT INTO recent_objects \
             (server_name, \"database\", \"schema\", name, last_used, uses) \
             VALUES ('example.test', ?, ?, ?, ?, 1)",
            params![database, schema, name, last_used],
        )
        .expect("a recent object");
}

/// The header of the recent branch of a database.
fn recent_header() -> String {
    format!("{} Recent", icons::CLOCK_COUNTER_CLOCKWISE)
}

/// The app on its open connection, its tree answered with the database `Sales` and opened to it.
fn tree_open_to_sales(
    app: &mut App,
    sent: &Receiver<Command>,
    events: &Sender<Event>,
    ctx: &egui::Context,
) -> Vec<String> {
    frame(app, ctx, Vec::new());
    let (request_id, node) = explore_sent(sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("Sales")],
        })
        .unwrap();
    app.drain_events();
    frame(app, ctx, Vec::new());
    let database = text_center(ctx, |ui| app.show_panels(ui), "Sales");
    frame(app, ctx, press_and_release(database))
}

/// The `Explore` among what the app sent: a connection that named its database also asked for its
/// catalog, which sits in front of the tree's question.
fn explore_sent(sent: &Receiver<Command>) -> (u64, Node) {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Explore { request_id, node } => Some((request_id, node)),
            _ => None,
        })
        .expect("the tree asks for its databases")
}

/// Opens the branch of the tree named `header` and returns the frame that draws its rows: egui
/// lays a body out the frame after the click that opened it.
fn open_branch(app: &mut App, ctx: &egui::Context, header: &str) -> Vec<String> {
    let branch = text_center(ctx, |ui| app.show_panels(ui), header);
    frame(app, ctx, press_and_release(branch));
    frame(app, ctx, Vec::new())
}

/// A context that opens a branch the frame it is opened: egui tweens a branch open, so a test
/// would have to sit out that animation before the row it wants is on screen.
fn ctx_open_at_once() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.global_style_mut(|style| style.animation_time = 0.0);
    ctx
}

// A table the user works in is only one click away when every way of reaching it is remembered:
// the tree, `New query` and the palette each have to touch it, and touching it again is one row.
#[test]
fn every_way_a_table_opens_records_it_once() {
    /// One way the user opens the table.
    type Way = fn(&mut App);

    let ways: [(&str, Way); 3] = [
        ("a click on the table", |app: &mut App| {
            app.apply_explorer_action(
                APP_PROFILE,
                ExplorerAction::OpenTable {
                    database: "Sales".to_owned(),
                    schema: "dbo".to_owned(),
                    name: TABLE.to_owned(),
                },
            );
        }),
        ("a new query on the table", |app: &mut App| {
            app.apply_explorer_action(
                APP_PROFILE,
                ExplorerAction::NewQuery {
                    database: "Sales".to_owned(),
                    schema: Some("dbo".to_owned()),
                    table: Some(TABLE.to_owned()),
                },
            );
        }),
        ("the palette choosing the table", |app: &mut App| {
            app.apply_palette_action(PaletteAction::SelectTop {
                schema: "dbo".to_owned(),
                name: TABLE.to_owned(),
            });
        }),
    ];

    for (way, open) in ways {
        let (mut app, _sent, _events) = app_on_test_channels();
        connect_to(&mut app, "example.test", "Sales");

        open(&mut app);

        let recents = store(&app)
            .recent_objects("example.test", RECENT_LIMIT)
            .expect("recents");
        let rows = recents
            .get("Sales")
            .unwrap_or_else(|| panic!("{way}: the store holds {recents:?}"));
        assert_eq!(
            (rows[0].schema.as_str(), rows[0].name.as_str(), rows[0].uses),
            ("dbo", TABLE, 1),
            "{way}: one row, its first use counted"
        );
        assert_eq!(
            link(&app)
                .recents
                .get("Sales")
                .map(|rows| rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>()),
            Some(vec![TABLE]),
            "{way}: the tree draws from what the store now holds"
        );
    }
}

// the recent tables have to lead the tree, newest first, and say how long ago they were opened:
// below the stars, out of order, or without their age, the user still hunts for the table.
#[test]
fn recent_tables_show_above_favorites_newest_first_with_their_age() {
    let (mut app, sent, events) = app_on_test_channels();
    let now = now_ms();
    {
        let store = store(&app);
        seeded(store, "Sales", "dbo", "Contract", now);
        seeded(store, "Sales", "dbo", "Invoice", now - 30 * 3_600_000);
        seeded(store, "Sales", "dbo", "Zip", now - 5 * DAY);
        store
            .set_favorite_table(
                &test_key("Sales"),
                &TableRef {
                    schema: "dbo".to_owned(),
                    name: "Invoice".to_owned(),
                },
                true,
            )
            .expect("a star");
    }
    events
        .send(Event::ContextChanged(test_key("Sales")))
        .unwrap();
    app.drain_events();

    let ctx = ctx_open_at_once();
    tree_open_to_sales(&mut app, &sent, &events, &ctx);
    let drawn = open_branch(&mut app, &ctx, &recent_header());
    for age in ["today", "yesterday", "5 d"] {
        assert!(names(&drawn, age), "the age of each row: {drawn:?}");
    }

    let recent = text_center(&ctx, |ui| app.show_panels(ui), &recent_header());
    let favorites = text_center(
        &ctx,
        |ui| app.show_panels(ui),
        &format!("{} Favorites", icons::STAR),
    );
    assert!(
        recent.y < favorites.y,
        "Recent above ★ Favorites: {recent:?} {favorites:?}"
    );
    let contract = text_center(&ctx, |ui| app.show_panels(ui), "Contract");
    let invoice = text_center(
        &ctx,
        |ui| app.show_panels(ui),
        &format!("{}{}Invoice", icons::STAR, icons::TABLE),
    );
    let zip = text_center(&ctx, |ui| app.show_panels(ui), "Zip");
    assert!(
        contract.y < invoice.y && invoice.y < zip.y,
        "newest first: {contract:?} {invoice:?} {zip:?}"
    );
    let today = text_center(&ctx, |ui| app.show_panels(ui), "today");
    assert!(
        today.x > contract.x.max(invoice.x).max(zip.x),
        "the age sits at the right of the row: {today:?}"
    );
}

// a recent row that only looks like a table row costs the user the click they made: it opens its
// rows the way the same table under its schema does.
#[test]
fn clicking_a_recent_row_opens_its_rows() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "Sales");
    {
        let store = store(&app);
        seeded(store, "Sales", "dbo", TABLE, now_ms());
    }
    events
        .send(Event::ContextChanged(test_key("Sales")))
        .unwrap();
    app.drain_events();

    let ctx = ctx_open_at_once();
    tree_open_to_sales(&mut app, &sent, &events, &ctx);
    open_branch(&mut app, &ctx, &recent_header());
    let row = text_center(&ctx, |ui| app.show_panels(ui), TABLE);
    frame(&mut app, &ctx, press_and_release(row));

    assert_eq!(
        app.tabs.active().title,
        format!("dbo.{TABLE}"),
        "a table tab"
    );
    assert!(
        app.tabs.active().table().is_some(),
        "browsing the table, not a free query"
    );
    assert!(
        sent.try_iter().any(|command| matches!(
            &command,
            Command::Execute { sql, .. }
                if sql == "SELECT TOP (1000) * FROM [Sales].[dbo].[Contract];"
        )),
        "and its rows are asked for"
    );
}

// a database the user opened nothing in has no recent branch: an empty one takes the place of the
// schemas and says nothing.
#[test]
fn a_database_without_recent_tables_shows_no_recent_row() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "Sales");
    store(&app)
        .set_favorite_table(
            &test_key("Sales"),
            &TableRef {
                schema: "dbo".to_owned(),
                name: TABLE.to_owned(),
            },
            true,
        )
        .expect("a star");
    events
        .send(Event::ContextChanged(test_key("Sales")))
        .unwrap();
    app.drain_events();

    let ctx = ctx_open_at_once();
    let drawn = tree_open_to_sales(&mut app, &sent, &events, &ctx);

    assert!(
        names(&drawn, &format!("{} Favorites", icons::STAR)),
        "the starred table is still there: {drawn:?}"
    );
    assert!(!names(&drawn, &recent_header()), "no recent row: {drawn:?}");
}

// a store that refuses to remember the tables the user opened must not cost them the table they
// just opened: the tab opens and runs, and the status line says what was not remembered.
#[test]
fn a_refused_touch_still_opens_the_table_and_says_so() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .conn()
        .execute(
            "CREATE TRIGGER recent_refused BEFORE INSERT ON recent_objects \
             BEGIN SELECT RAISE(ABORT, 'the store is read only'); END",
            [],
        )
        .expect("a trigger refusing every recent row");
    let (mut app, sent, _events) = app_on_channels(Some(store), None);
    connect_to(&mut app, "example.test", "Sales");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::OpenTable {
            database: "Sales".to_owned(),
            schema: "dbo".to_owned(),
            name: TABLE.to_owned(),
        },
    );

    assert_eq!(
        app.tabs.active().title,
        format!("dbo.{TABLE}"),
        "the tab opened"
    );
    assert!(
        sent.try_iter().any(|command| matches!(
            &command,
            Command::Execute { sql, .. }
                if sql == "SELECT TOP (1000) * FROM [Sales].[dbo].[Contract];"
        )),
        "and its rows are asked for"
    );
    assert!(
        status_says(&mut app, "recent tables are not saved"),
        "the touch that failed is said"
    );
}
