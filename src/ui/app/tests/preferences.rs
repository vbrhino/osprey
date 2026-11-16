use rusqlite::params;

use super::*;
use crate::store::settings::{Preferences, TextSize, TreeView};

/// The database every test here opens its tree to.
const DATABASE: &str = "Sales";

/// The table the tree of these tests lists under `dbo`, and the rows the metadata brought back for
/// it, drawn at the right of its row.
const TABLE: &str = "orders";
const TABLE_ROWS: u64 = 42;

/// Writes `name` of `schema` in `database` of `example.test` into the store's recent list, opened
/// now.
fn seeded(store: &Store, database: &str, schema: &str, name: &str) {
    store
        .conn()
        .execute(
            "INSERT INTO recent_objects \
             (server_name, \"database\", \"schema\", name, last_used, uses) \
             VALUES ('example.test', ?, ?, ?, ?, 1)",
            params![database, schema, name, now_ms()],
        )
        .expect("a recent object");
}

/// A context with the look of the running app — the theme installed, so the text size the app saves
/// lands on the style the test reads — and a branch open the frame it is opened.
fn ctx_as_app() -> egui::Context {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    ctx.global_style_mut(|style| style.animation_time = 0.0);
    ctx
}

/// One frame of the menu bar over the panels: the way a user reaches a menu.
fn window(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
    let output = ctx.run_ui(window_input(events), |ui| {
        app.show_menu(ui);
        app.show_panels(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    text_of(&drawn)
}

/// Clicks where the window, with the menus it has open, draws `wanted`.
fn click(app: &mut App, ctx: &egui::Context, wanted: &str) {
    let pos = text_center(
        ctx,
        |ui| {
            app.show_menu(ui);
            app.show_panels(ui);
        },
        wanted,
    );
    window(app, ctx, press_and_release(pos));
}

/// Clicks `Preferences`, the submenu `group`, and the entry `entry` of that submenu.
fn choose(app: &mut App, ctx: &egui::Context, group: &str, entry: &str) {
    click(app, ctx, PREFERENCES);
    click(app, ctx, group);
    click(app, ctx, entry);
}

/// Where the open submenu draws the entry one row under `above`: the `Recent` switch carries the same
/// name as the branch of the tree, so the menu is reached under the entry a test can name.
fn under(app: &mut App, ctx: &egui::Context, above: &str) -> egui::Pos2 {
    let row = text_center(
        ctx,
        |ui| {
            app.show_menu(ui);
            app.show_panels(ui);
        },
        above,
    );
    let mut y = |name: &str| {
        text_center(
            ctx,
            |ui| {
                app.show_menu(ui);
                app.show_panels(ui);
            },
            name,
        )
        .y
    };
    let pitch = y(ROW_COUNTS) - y(STICKY_PATH);
    egui::pos2(row.x, row.y + pitch)
}

/// A press and a release of the right button at `pos`: what opens a row's context menu.
fn right_click_at(pos: egui::Pos2) -> Vec<egui::Event> {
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

/// The header of the branch of the objects opened last.
fn recent_header() -> String {
    format!("{} Recent", icons::CLOCK_COUNTER_CLOCKWISE)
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

/// The tree of the test connection answered with [`DATABASE`] and opened down to the rows of `dbo`,
/// whose table carries `rows` at the right of its row.
fn open_tree(
    app: &mut App,
    sent: &Receiver<Command>,
    events: &Sender<Event>,
    ctx: &egui::Context,
    rows: Option<u64>,
) {
    window(app, ctx, Vec::new());
    let (request_id, node) = explore_sent(sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item(DATABASE)],
        })
        .unwrap();
    app.drain_events();
    frame(app, ctx, Vec::new());
    let database = text_center(ctx, |ui| app.show_panels(ui), DATABASE);
    frame(app, ctx, press_and_release(database));
    let (request_id, node) = explore_sent(sent);
    let Node::Contents { database } = node else {
        panic!("the tree asks a database for its contents");
    };
    events
        .send(Event::Contents {
            request_id,
            database,
            objects: vec![
                DbObject {
                    schema: "dbo".to_owned(),
                    name: TABLE.to_owned(),
                    kind: ObjectKind::Table,
                    rows,
                },
                DbObject {
                    schema: "dbo".to_owned(),
                    name: "all_orders".to_owned(),
                    kind: ObjectKind::View,
                    rows: None,
                },
            ],
        })
        .unwrap();
    app.drain_events();
    frame(app, ctx, Vec::new());
    let schema = text_center(ctx, |ui| app.show_panels(ui), "dbo");
    frame(app, ctx, press_and_release(schema));
    frame(app, ctx, Vec::new());
}

/// Which of `entries` the open submenu marks with the dot of a chosen radio: a chosen radio paints a
/// small filled circle to the left of its label; the ring every radio carries is twice as wide.
fn marked(app: &mut App, ctx: &egui::Context, entries: &[&str]) -> Vec<String> {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.show_menu(ui);
        app.show_panels(ui);
    });
    let labels: Vec<(String, egui::Rect)> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                clipped.shape.visual_bounding_rect(),
            )),
            _ => None,
        })
        .collect();
    let dots: Vec<egui::Pos2> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Circle(circle) if circle.radius < 4.0 => Some(circle.center),
            _ => None,
        })
        .collect();
    output.drop_without_applying_deltas();
    entries
        .iter()
        .filter(|entry| {
            labels.iter().any(|(text, rect)| {
                text == *entry
                    && dots.iter().any(|dot| {
                        (dot.y - rect.center().y).abs() < 4.0
                            && dot.x < rect.min.x
                            && dot.x > rect.min.x - 20.0
                    })
            })
        })
        .map(|entry| (*entry).to_owned())
        .collect()
}

/// The body and monospace size, item spacing and indent the window draws with.
fn look(ctx: &egui::Context) -> (f32, f32, egui::Vec2, f32) {
    let style = ctx.global_style();
    (
        style.text_styles[&egui::TextStyle::Body].size,
        style.text_styles[&egui::TextStyle::Monospace].size,
        style.spacing.item_spacing,
        style.spacing.indent,
    )
}

// a choice in the Preferences menu that reaches the store but not the trees, or a `View options`
// menu that still marks the view the app no longer draws, shows the user two answers to one question.
#[test]
fn the_preferences_menu_switches_the_trees_and_the_view_menu_marks_the_same_choice() {
    let (mut app, sent, events) = app_on_test_channels();
    let ctx = ctx_as_app();
    open_tree(&mut app, &sent, &events, &ctx, Some(TABLE_ROWS));

    let drawn = window(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, "Tables1") && names(&drawn, TABLE),
        "the grouped view lights one chip row over the open database: {drawn:?}"
    );

    choose(&mut app, &ctx, TREE, "Filtered view");
    assert_eq!(
        store(&app).tree_view().expect("the view reads back"),
        TreeView::Filtered,
        "the menu writes the one setting the trees read"
    );
    let drawn = window(&mut app, &ctx, Vec::new());
    assert!(
        !names(&drawn, "Tables1") && names(&drawn, TABLE),
        "the tree draws the filtered view the menu chose: {drawn:?}"
    );

    // the `View options` of a row marks the view the Preferences menu chose
    let row = text_center(&ctx, |ui| app.show_panels(ui), TABLE);
    window(&mut app, &ctx, right_click_at(row));
    click(&mut app, &ctx, "View options");
    assert_eq!(
        marked(&mut app, &ctx, &["Grouped view", "Filtered view"]),
        ["Filtered view"],
        "the row's own menu marks the choice, not the view it no longer draws"
    );
}

// a switch that reaches the store but not the tree keeps on screen what the user switched off: the
// counts beside the table rows and the branch of the objects opened last.
#[test]
fn switching_off_row_counts_or_recent_in_the_menu_takes_it_out_of_the_tree() {
    let (mut app, sent, events) = app_on_test_channels();
    seeded(store(&app), DATABASE, "dbo", TABLE);
    events
        .send(Event::ContextChanged(test_key(DATABASE)))
        .unwrap();
    app.drain_events();
    let ctx = ctx_as_app();
    open_tree(&mut app, &sent, &events, &ctx, Some(TABLE_ROWS));

    let drawn = window(&mut app, &ctx, Vec::new());
    assert!(
        names(&drawn, &TABLE_ROWS.to_string()) && names(&drawn, &recent_header()),
        "a table row says how many rows it holds and the objects opened last have a branch: {drawn:?}"
    );

    choose(&mut app, &ctx, TREE, ROW_COUNTS);
    let drawn = window(&mut app, &ctx, Vec::new());
    assert!(
        !names(&drawn, &TABLE_ROWS.to_string()) && names(&drawn, TABLE),
        "the counts are off and the rows stay: {drawn:?}"
    );
    assert!(
        !store(&app).preferences().expect("read back").row_counts,
        "the switch is saved"
    );

    click(&mut app, &ctx, PREFERENCES);
    click(&mut app, &ctx, TREE);
    let pos = under(&mut app, &ctx, ROW_COUNTS);
    window(&mut app, &ctx, press_and_release(pos));
    let drawn = window(&mut app, &ctx, Vec::new());
    assert!(
        !names(&drawn, &recent_header()) && names(&drawn, TABLE),
        "the branch of the objects opened last is off: {drawn:?}"
    );
    assert!(
        !store(&app).preferences().expect("read back").recent,
        "and saved"
    );
}

// a preset that is saved but never put on the style, or one that leaves the spacing of the preset
// before it, keeps the text the size the user did not pick.
#[test]
fn the_text_size_menu_puts_the_preset_on_the_style_the_window_draws_with() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let ctx = ctx_as_app();

    choose(&mut app, &ctx, TEXT_SIZE, "Big");
    assert_eq!(
        look(&ctx),
        (15.0, 15.0, egui::vec2(8.0, 6.0), 18.0),
        "Big sets the text and keeps the spacing of the app"
    );

    choose(&mut app, &ctx, TEXT_SIZE, "Compact");
    assert_eq!(
        look(&ctx),
        (12.0, 12.0, egui::vec2(6.0, 3.0), 10.0),
        "Compact pulls the rows together and spends less of a narrow panel on nesting"
    );
    assert_eq!(
        store(&app).preferences().expect("read back").text_size,
        TextSize::Compact,
        "the size is saved for the next start"
    );
}

// a preference that is saved but not read back at the next start, or a text size that is read and
// never put on the style, shows the user a different app than the one they left.
#[test]
fn a_restart_comes_up_with_the_saved_preferences_and_their_text_size() {
    let dir = std::env::temp_dir().join(format!("osprey-preferences-{}", std::process::id()));
    let path = dir.join("store.sqlite3");
    let chosen;
    {
        let opened = Store::open(&path).expect("store");
        let ctx = egui::Context::default();
        let mut app = App::with_env(&ctx, opened, fake_keychain());
        choose(&mut app, &ctx, TREE, "Filtered view");
        choose(&mut app, &ctx, TEXT_SIZE, "Compact");
        chosen = app.preferences;
        assert_eq!(store(&app).preferences().expect("saved"), chosen);
    }

    let ctx = egui::Context::default();
    let reopened = Store::open(&path).expect("reopen");
    let app = App::with_env(&ctx, reopened, fake_keychain());
    assert_eq!(
        app.preferences,
        Preferences {
            tree_view: TreeView::Filtered,
            sticky_path: true,
            row_counts: true,
            recent: true,
            text_size: TextSize::Compact,
        },
        "the next start reads every choice back"
    );
    assert_eq!(
        look(&ctx),
        (12.0, 12.0, egui::vec2(6.0, 3.0), 10.0),
        "and starts in the text size it saved"
    );
    drop(app);
    std::fs::remove_dir_all(&dir).expect("clean up");
}

// an `All settings…` that opens nothing leaves a menu entry that does nothing; that the gear of the
// connection bar opens this same window is what the accessibility suite already pins.
#[test]
fn all_settings_in_the_menu_opens_the_settings_window() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let ctx = ctx_as_app();

    click(&mut app, &ctx, PREFERENCES);
    click(&mut app, &ctx, ALL_SETTINGS);
    // egui lays a window out the frame after it is asked for
    frame_of(|ui| app.show_settings(ui), &ctx, Vec::new());
    let drawn = frame_of(|ui| app.show_settings(ui), &ctx, Vec::new());
    assert!(names(&drawn, "Settings"), "{drawn:?}");
}
