use rusqlite::params;

use super::*;
use crate::model::format::{CellFormat, DateFormat, NullDisplay, NumberFormat};
use crate::store::settings::{
    EditorFontSize, EditorPrefs, Preferences, TabWidth, TextSize, TreeView,
};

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

/// A folder of its own for a store file, gone when the test is done — also when an assert fails
/// halfways through it.
struct StoreDir(std::path::PathBuf);

impl StoreDir {
    /// A folder no other test's store file is in.
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("osprey-preferences-{}", std::process::id())))
    }

    /// The store file inside the folder.
    fn path(&self) -> std::path::PathBuf {
        self.0.join("store.sqlite3")
    }
}

impl Drop for StoreDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What one frame of the menu bar over the panels paints.
fn shapes(
    app: &mut App,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> Vec<egui::epaint::ClippedShape> {
    let output = ctx.run_ui(window_input(events), |ui| {
        app.show_menu(ui);
        app.show_panels(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    drawn
}

/// One frame of the menu bar over the panels: the way a user reaches a menu.
fn window(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
    text_of(&shapes(app, ctx, events))
}

/// One frame of the menu, the bar of the connection and the panels: where the gear that opens the
/// settings lives.
fn window_with_bar(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
    let output = ctx.run_ui(window_input(events), |ui| {
        app.show_menu(ui);
        app.show_connection(ui);
        app.show_panels(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    text_of(&drawn)
}

/// Where the frame with the bar draws the widget named exactly `wanted`: the point to click it.
fn bar_center(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.show_menu(ui);
        app.show_connection(ui);
        app.show_panels(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    drawn
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == wanted => {
                Some(clipped.shape.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{wanted} is drawn in the bar: {:?}", text_of(&drawn)))
}

/// Where the pinned path lies over the connections panel: the caret between the parts of the path,
/// inside the width of that panel. The button that folds the side panel away carries the same glyph,
/// far to the right.
fn pinned_path(painted: &[egui::epaint::ClippedShape]) -> Option<egui::Rect> {
    painted.iter().find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) if text.galley.text() == icons::CARET_RIGHT => {
            let rect = clipped.shape.visual_bounding_rect();
            (rect.min.x < 400.0).then_some(rect)
        }
        _ => None,
    })
}

/// Where the open menus draw the entry named exactly `wanted`: a menu entry carries no glyph, so
/// this does not answer to the tree's row of the same name — the `Recent` switch of the menu and the
/// `Recent` branch of the tree are two different things to click.
fn entry_center(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.show_menu(ui);
        app.show_panels(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    drawn
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == wanted => {
                Some(clipped.shape.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{wanted} is drawn in a menu: {:?}", text_of(&drawn)))
}

/// Clicks where the open menus draw `wanted`.
fn click(app: &mut App, ctx: &egui::Context, wanted: &str) {
    let pos = entry_center(app, ctx, wanted);
    window(app, ctx, press_and_release(pos));
}

/// Clicks `Preferences`, the submenu `group`, and the entry `entry` of that submenu.
fn choose(app: &mut App, ctx: &egui::Context, group: &str, entry: &str) {
    click(app, ctx, PREFERENCES);
    click(app, ctx, group);
    click(app, ctx, entry);
}

/// Where the open menus draw `wanted`, taking the last shape with that text: a menu is an overlay
/// over the panels, so a grid cell of the same name lies before its entry.
fn menu_center(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.show_menu(ui);
        app.show_panels(ui);
    });
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    drawn
        .iter()
        .rev()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == wanted => {
                Some(clipped.shape.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{wanted} is drawn in a menu: {:?}", text_of(&drawn)))
}

/// Clicks down a path of open menus: `Preferences`, `Grid`, `Numbers`, the entry of that submenu.
fn pick(app: &mut App, ctx: &egui::Context, path: &[&str]) {
    for entry in path {
        let pos = menu_center(app, ctx, entry);
        window(app, ctx, press_and_release(pos));
    }
}

/// A `bigint` and a `date` of two rows, the second row's number NULL.
fn grid_set() -> ResultSet {
    let columns = [("n", "bigint"), ("day", "date")]
        .map(|(name, type_name)| ColumnMeta {
            name: name.to_owned(),
            type_name: type_name.to_owned(),
        })
        .to_vec();
    let mut set = ResultSet::new(columns);
    for cell in [
        Some("1234567"),
        Some("2026-11-16"),
        None,
        Some("2026-12-01"),
    ] {
        set.push_cell(|text| match cell {
            Some(value) => {
                text.push_str(value);
                true
            }
            None => false,
        })
        .expect("room");
    }
    set
}

/// Runs a query on the test connection and hands it the rows of [`grid_set`], the way the DB thread
/// does, so the results area has a grid to draw.
fn open_grid(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    connect_to(app, "example.test", "shop");
    app.run("SELECT n, day FROM shop.dbo.orders;".to_owned());
    sent_execute(sent);
    let query_id = link_mut(app).session.query_id;
    let set = grid_set();
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: set.columns().to_vec(),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: set,
        })
        .unwrap();
    app.drain_events();
    finish_query(app, events);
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

/// Answers the tree's question about [`DATABASE`] with the objects of `dbo`: [`TABLE`] carrying
/// `rows` at the right of its row and a view beside it.
fn answer_objects(
    app: &mut App,
    sent: &Receiver<Command>,
    events: &Sender<Event>,
    rows: Option<u64>,
) {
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
    answer_objects(app, sent, events, rows);
    frame(app, ctx, Vec::new());
    let schema = text_center(ctx, |ui| app.show_panels(ui), "dbo");
    frame(app, ctx, press_and_release(schema));
    frame(app, ctx, Vec::new());
}

/// The tree opened down to `count` tables of `dbo`, named `t000` and up: long enough that its first
/// rows scroll out of the panel.
fn open_long_tree(
    app: &mut App,
    sent: &Receiver<Command>,
    events: &Sender<Event>,
    ctx: &egui::Context,
    count: usize,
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
            objects: (0..count)
                .map(|n| DbObject {
                    schema: "dbo".to_owned(),
                    name: format!("t{n:03}"),
                    kind: ObjectKind::Table,
                    rows: Some(1),
                })
                .collect(),
        })
        .unwrap();
    app.drain_events();
    frame(app, ctx, Vec::new());
    let schema = text_center(ctx, |ui| app.show_panels(ui), "dbo");
    frame(app, ctx, press_and_release(schema));
    frame(app, ctx, Vec::new());
}

/// One wheel notch of `delta` points, as the panel's scroll area sees it.
fn wheel(delta: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, delta),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The connections panel scrolled down `notches` notches of 2 000 px: what it draws there.
fn scroll_tree(
    app: &mut App,
    ctx: &egui::Context,
    notches: usize,
) -> Vec<egui::epaint::ClippedShape> {
    let over = egui::pos2(100.0, 400.0);
    let mut events = vec![egui::Event::PointerMoved(over)];
    let mut painted = Vec::new();
    for _ in 0..notches {
        events.push(wheel(-2_000.0));
        painted = shapes(app, ctx, events);
        events = vec![egui::Event::PointerMoved(over)];
    }
    for _ in 0..4 {
        painted = shapes(app, ctx, Vec::new());
    }
    painted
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

/// The size `wanted` is drawn at in one frame over the whole window: the editor's buffer, a grid
/// cell and a tree row all answer by the text they show, a tree row by its name behind the glyph.
fn drawn_font(ctx: &egui::Context, app: &mut App, wanted: &str) -> f32 {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.show_menu(ui);
        app.show_panels(ui);
        app.show_editor(ui);
        app.show_results(ui);
    });
    let painted = output.shapes.clone();
    output.drop_without_applying_deltas();
    painted
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape)
                if shape.galley.text() == wanted || name_of(shape.galley.text()) == wanted =>
            {
                shape
                    .galley
                    .job
                    .sections
                    .first()
                    .map(|section| section.format.font_id.size)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", text_of(&painted)))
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

    // the menu itself marks the view it chose, not the one it started with
    click(&mut app, &ctx, PREFERENCES);
    click(&mut app, &ctx, TREE);
    assert_eq!(
        marked(&mut app, &ctx, &["Grouped view", "Filtered view"]),
        ["Filtered view"],
        "the Preferences menu marks its own choice"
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
    assert!(
        marked(&mut app, &ctx, &["Grouped view", "Filtered view"]) == ["Grouped view"],
        "the switches of the `Tree` submenu sit under the two views the submenu still marks"
    );
    click(&mut app, &ctx, RECENT);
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

// a pinned path the menu switches off has to go from the panel too: the strip is drawn by the panel
// out of what the menu saved, and one that stays names a header no row on screen sits under.
#[test]
fn switching_off_sticky_path_in_the_menu_takes_the_pinned_path_off_the_tree() {
    let (mut app, sent, events) = app_on_test_channels();
    let ctx = ctx_as_app();
    open_long_tree(&mut app, &sent, &events, &ctx, 120);

    let painted = scroll_tree(&mut app, &ctx, 2);
    assert!(
        pinned_path(&painted).is_some(),
        "the path of the header that scrolled away is pinned above the list: {:?}",
        text_of(&painted)
    );

    choose(&mut app, &ctx, TREE, STICKY_PATH);
    let painted = shapes(&mut app, &ctx, Vec::new());
    assert!(
        pinned_path(&painted).is_none(),
        "the switch is off, yet the pinned path still lies over the list: {:?}",
        text_of(&painted)
    );
    assert!(
        !store(&app).preferences().expect("read back").sticky_path,
        "and saved"
    );
}

// a preset that is saved but never put on the style, or one that leaves the spacing of the preset
// before it, keeps the text the size the user did not pick.
#[test]
fn the_text_size_menu_puts_the_preset_on_the_style_the_window_draws_with() {
    // what an app that never chose a size starts with
    let untouched = ctx_as_app();
    let _fresh = App::with_env(
        &untouched,
        Store::open_in_memory().expect("store"),
        fake_keychain(),
    );
    let normal = look(&untouched);

    let (mut app, _sent, _events) = app_on_test_channels();
    let ctx = ctx_as_app();

    choose(&mut app, &ctx, TEXT_SIZE, "Big");
    let big = look(&ctx);
    assert!(
        normal.0 < big.0 && normal.1 < big.1,
        "Big makes the body and the monospace text larger than the app starts with: \
         {normal:?} against {big:?}"
    );

    choose(&mut app, &ctx, TEXT_SIZE, "Compact");
    let compact = look(&ctx);
    assert!(
        compact.0 < normal.0 && compact.1 < normal.1,
        "Compact makes both smaller: {normal:?} against {compact:?}"
    );
    assert_eq!(
        compact.2,
        egui::vec2(6.0, 3.0),
        "Compact pulls the rows together"
    );
    assert!(
        compact.3 < normal.3,
        "and spends less of a narrow panel on nesting"
    );
    assert_eq!(
        store(&app).preferences().expect("read back").text_size,
        TextSize::Compact,
        "the size is saved for the next start"
    );

    choose(&mut app, &ctx, TEXT_SIZE, "Normal");
    assert_eq!(
        look(&ctx),
        normal,
        "back to Normal, the window draws exactly what an app that never chose draws"
    );
}

// a preference that is saved but not read back at the next start, or a text size that is read and
// never put on the style, shows the user a different app than the one they left.
#[test]
fn a_restart_comes_up_with_the_saved_preferences_and_their_text_size() {
    let dir = StoreDir::new();
    let path = dir.path();
    let chosen;
    {
        let opened = Store::open(&path).expect("store");
        let (mut app, sent, events) = app_on_channels(Some(opened), None);
        let ctx = ctx_as_app();
        open_tree(&mut app, &sent, &events, &ctx, Some(TABLE_ROWS));
        choose(&mut app, &ctx, TREE, "Filtered view");
        choose(&mut app, &ctx, TREE, ROW_COUNTS);
        choose(&mut app, &ctx, TEXT_SIZE, "Compact");
        pick(&mut app, &ctx, &[PREFERENCES, EDITOR, "Small"]);
        choose(&mut app, &ctx, EDITOR, LINE_NUMBERS);
        choose(&mut app, &ctx, EDITOR, WRAP_LINES);
        pick(&mut app, &ctx, &[PREFERENCES, EDITOR, "2"]);
        chosen = app.preferences;
        assert_eq!(store(&app).preferences().expect("saved"), chosen);
    }

    let ctx = ctx_as_app();
    let reopened = Store::open(&path).expect("reopen");
    let app = App::with_env(&ctx, reopened, fake_keychain());
    assert_eq!(
        app.preferences,
        Preferences {
            tree_view: TreeView::Filtered,
            sticky_path: true,
            row_counts: false,
            recent: true,
            text_size: TextSize::Compact,
            numbers: NumberFormat::Plain,
            dates: DateFormat::Iso,
            null: NullDisplay::Null,
            editor: EditorPrefs {
                font_size: EditorFontSize::Small,
                line_numbers: false,
                wrap: true,
                tab_width: TabWidth::Two,
            },
            reconnect_at_start: true,
        },
        "the next start reads every choice back, the switch it turned off included"
    );
    assert_eq!(
        look(&ctx),
        (12.0, 12.0, egui::vec2(6.0, 3.0), 10.0),
        "and starts in the text size it saved"
    );

    // the menu of the restarted app marks what it reads back, and the tree draws it
    let (mut app, sent, events) = {
        drop(app);
        let again = Store::open(&path).expect("reopen");
        app_on_channels(Some(again), None)
    };
    let ctx = ctx_as_app();
    open_tree(&mut app, &sent, &events, &ctx, Some(TABLE_ROWS));
    let drawn = window(&mut app, &ctx, Vec::new());
    assert!(
        !names(&drawn, &TABLE_ROWS.to_string()) && names(&drawn, TABLE),
        "the restarted app draws its tree without the counts the user switched off: {drawn:?}"
    );
    click(&mut app, &ctx, PREFERENCES);
    click(&mut app, &ctx, TREE);
    assert_eq!(
        marked(&mut app, &ctx, &["Grouped view", "Filtered view"]),
        ["Filtered view"],
        "and its menu marks the view it came back with"
    );
}

// an `All settings…` that opens another window than the gear, or nothing at all, leaves the user
// two entries and one settings window.
#[test]
fn all_settings_in_the_menu_opens_the_same_window_as_the_gear() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let ctx = ctx_as_app();

    click(&mut app, &ctx, PREFERENCES);
    click(&mut app, &ctx, ALL_SETTINGS);
    // egui lays a window out the frame after it is asked for
    frame_of(|ui| app.show_settings(ui), &ctx, Vec::new());
    let from_menu = frame_of(|ui| app.show_settings(ui), &ctx, Vec::new());
    assert!(names(&from_menu, "Settings"), "{from_menu:?}");

    app.settings_open = false;
    let gear = bar_center(&mut app, &ctx, SETTINGS);
    window_with_bar(&mut app, &ctx, press_and_release(gear));
    frame_of(|ui| app.show_settings(ui), &ctx, Vec::new());
    let from_gear = frame_of(|ui| app.show_settings(ui), &ctx, Vec::new());
    assert_eq!(
        from_gear, from_menu,
        "the gear of the connection bar opens the window the menu opened"
    );
}

// a format that reaches the store but not the grid keeps the server's text on screen; one that
// only switches by running the query again asks the user for a query they never made.
#[test]
fn the_grid_menu_draws_its_formats_on_the_rows_on_screen_and_null_as_the_menu_chose() {
    let (mut app, sent, events) = app_on_test_channels();
    open_grid(&mut app, &sent, &events);
    let ctx = ctx_as_app();

    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, "1234567") && names(&drawn, "2026-11-16") && names(&drawn, "NULL"),
        "an app that never chose a format draws the text the server sent: {drawn:?}"
    );

    pick(&mut app, &ctx, &[PREFERENCES, GRID, NUMBERS, "1.234,56"]);
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, "1.234.567") && !names(&drawn, "1234567"),
        "the rows on screen read in the number format the menu chose: {drawn:?}"
    );

    pick(&mut app, &ctx, &[PREFERENCES, GRID, DATES, "16/11/2026"]);
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, "16/11/2026") && !names(&drawn, "2026-11-16"),
        "and the day the way the user reads it: {drawn:?}"
    );

    pick(&mut app, &ctx, &[PREFERENCES, GRID, NULL, "∅"]);
    let painted = colored(|ui| app.show_results(ui));
    let weak = egui::Context::default()
        .global_style()
        .visuals
        .weak_text_color();
    assert!(
        painted
            .iter()
            .any(|(text, color)| text == "∅" && *color == weak),
        "NULL is drawn as ∅ in the weak colour: {painted:?}"
    );

    pick(&mut app, &ctx, &[PREFERENCES, GRID, NULL, "empty"]);
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        !names(&drawn, "NULL") && !names(&drawn, "∅") && names(&drawn, "1.234.567"),
        "`empty` leaves the NULL cell without any text and keeps the rest: {drawn:?}"
    );

    assert!(
        no_run_sent(&sent),
        "switching a format draws the rows again, it never runs the query again"
    );
    let saved = store(&app).preferences().expect("read back");
    assert_eq!(
        (saved.numbers, saved.dates, saved.null),
        (
            NumberFormat::Dot,
            DateFormat::DayMonthYear,
            NullDisplay::Empty
        ),
        "and every grid choice is kept for the next start"
    );
}

// widths sampled for the format the grid no longer draws size the columns for text that is not on
// screen: `1.234.567` is wider than `1234567` and gets elided in a column measured for seven.
#[test]
fn a_format_switch_resamples_the_widths_of_the_grid_on_screen() {
    let (mut app, sent, events) = app_on_test_channels();
    open_grid(&mut app, &sent, &events);
    let ctx = ctx_as_app();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let before = app.widths.clone();
    assert_eq!(
        app.width_formats,
        CellFormat::default(),
        "an app that never chose a format samples the text the server sent"
    );

    pick(&mut app, &ctx, &[PREFERENCES, GRID, NUMBERS, "1.234,56"]);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let after = app.widths.clone();
    assert_eq!(
        app.width_formats.numbers,
        NumberFormat::Dot,
        "the app knows which format its widths were sampled for"
    );
    assert!(
        after[0][0] > before[0][0],
        "the number column is measured on `1.234.567`, nine characters where the arena holds \
         seven: {before:?} against {after:?}"
    );
}

// a `Grid` submenu that marks the format the grid does not draw shows the user two answers to one
// question.
#[test]
fn the_grid_menu_marks_the_format_the_grid_draws_now() {
    let (mut app, sent, events) = app_on_test_channels();
    open_grid(&mut app, &sent, &events);
    let ctx = ctx_as_app();

    pick(&mut app, &ctx, &[PREFERENCES, GRID, DATES, "16/11/2026"]);
    click(&mut app, &ctx, PREFERENCES);
    click(&mut app, &ctx, GRID);
    click(&mut app, &ctx, DATES);
    assert_eq!(
        marked(&mut app, &ctx, &["2026-11-16", "16/11/2026"]),
        ["16/11/2026"],
        "the `Dates` submenu marks the format it chose, not the one it started with"
    );
}

// a `Start` entry bound to a copy the app never saves, or writing under a name the start does not
// read, leaves the switch marked and the connections away anyway.
#[test]
fn the_start_submenu_writes_the_switch_the_next_start_reads() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let ctx = ctx_as_app();

    choose(&mut app, &ctx, START, RECONNECT_AT_START);

    assert!(
        !app.preferences.reconnect_at_start,
        "the entry switches the app"
    );
    assert!(
        !store(&app)
            .preferences()
            .expect("read back")
            .reconnect_at_start,
        "and writes the one setting the next start reads"
    );
}

// an editor size that reaches the grid and the trees as well, or one that never reaches the
// editor's own text, turns one knob into three.
#[test]
fn the_editor_font_size_draws_the_editor_bigger_and_leaves_the_grid_and_the_trees_alone() {
    let (mut app, sent, events) = app_on_test_channels();
    let ctx = ctx_as_app();
    open_tree(&mut app, &sent, &events, &ctx, Some(TABLE_ROWS));
    open_grid(&mut app, &sent, &events);
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    let drawn = |app: &mut App, wanted: &str| drawn_font(&ctx, app, wanted);
    let before = (
        drawn(&mut app, "SELECT 1"),
        drawn(&mut app, "1234567"),
        drawn(&mut app, TABLE),
    );

    pick(&mut app, &ctx, &[PREFERENCES, EDITOR, "Big"]);

    let after = (
        drawn(&mut app, "SELECT 1"),
        drawn(&mut app, "1234567"),
        drawn(&mut app, TABLE),
    );
    assert!(
        after.0 > before.0,
        "the editor's buffer is drawn larger than it was: {before:?} against {after:?}"
    );
    assert_eq!(
        (after.1, after.2),
        (before.1, before.2),
        "the grid's cells and the tree's rows keep the size they had"
    );
    assert_eq!(
        store(&app)
            .preferences()
            .expect("read back")
            .editor
            .font_size,
        EditorFontSize::Big,
        "and the choice is kept for the next start"
    );
}
