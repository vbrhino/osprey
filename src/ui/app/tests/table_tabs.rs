use super::*;
use crate::sql::table_query::{Filter, TableQuery};
use crate::ui::icons;

/// The table the tree's click opens, and the SQL its tab runs for it.
const TABLE_SQL: &str = "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice];";

/// A set with these (`name`, `type`) columns and `cells` row-major; an empty cell is NULL.
pub(super) fn typed_set(columns: &[(&str, &str)], cells: &[&str]) -> ResultSet {
    let mut set = ResultSet::new(
        columns
            .iter()
            .map(|(name, type_name)| ColumnMeta {
                name: (*name).to_owned(),
                type_name: (*type_name).to_owned(),
            })
            .collect(),
    );
    for value in cells {
        set.push_cell(|text| {
            text.push_str(value);
            !value.is_empty()
        })
        .unwrap();
    }
    set
}

/// The rows of `shop` the tree's table has: a text column, a number column and a NULL.
fn rows() -> ResultSet {
    typed_set(
        &[("naam", "nvarchar"), ("qty", "int")],
        &["ada", "3", "bo", ""],
    )
}

/// The `Execute`s the app sent since the last look, in the order it sent them.
fn executes(sent: &Receiver<Command>) -> Vec<String> {
    sent.try_iter()
        .filter_map(|command| match command {
            Command::Execute { sql, .. } => Some(sql),
            _ => None,
        })
        .collect()
}

/// The chips of the table tab on screen.
fn chips(app: &mut App) -> Vec<Filter> {
    table_of(app).filters.clone()
}

/// The query the tab on screen browses its table with.
fn table_of(app: &mut App) -> &mut TableQuery {
    app.tabs
        .active()
        .table_mut()
        .expect("a tab browsing a table")
}

/// A press and a release of the secondary button at `pos`: the way a context menu opens.
pub(super) fn right_click_in(pos: egui::Pos2) -> Vec<egui::Event> {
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

/// Types `text` one character at a time, the way a keyboard does.
pub(super) fn typed(text: &str) -> Vec<egui::Event> {
    text.chars()
        .map(|letter| egui::Event::Text(letter.to_string()))
        .collect()
}

/// One frame of the results area, then a click on `wanted` in it.
pub(super) fn click_in_results(app: &mut App, ctx: &egui::Context, wanted: &str) {
    let at = text_center(ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), ctx, click_in(at));
}

/// Where the results area draws `wanted`: the point to click to hit it.
pub(super) fn results_at(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    text_center(ctx, |ui| app.show_results(ui), wanted)
}

/// Hands the query the app is running its rows, the way the DB thread does.
fn rows_of(app: &mut App, events: &Sender<Event>, set: ResultSet) {
    let query_id = link_mut(app).session.query_id;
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
}

/// A connected app on a table tab for `dbo.Invoice`: its first run answered, its rows on screen,
/// and its `Execute` taken off the channel, so what a test reads from `sent` next is what the tab
/// did afterwards.
pub(super) fn table_tab(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    connect_to(app, "example.test", "shop");
    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::OpenTable {
            database: "reporting".to_owned(),
            schema: "dbo".to_owned(),
            name: "Invoice".to_owned(),
        },
    );
    sent_execute(sent);
    rows_of(app, events, rows());
    finish_query(app, events);
}

/// The chip a header's menu adds for `column`, typed into with `value`.
fn chip_typed(app: &mut App, ctx: &egui::Context, column: &str, value: &str) {
    let header = results_at(app, ctx, column);
    frame_of(|ui| app.show_results(ui), ctx, right_click_in(header));
    click_in_results(app, ctx, "Filter on column");
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    frame_of(|ui| app.show_results(ui), ctx, typed(value));
}

// a click on a table name is how the rows get a tab of their own: a SELECT that only lands in the
// editor leaves the user looking at whatever the tab before it ran.
#[test]
fn a_clicked_table_name_opens_its_own_tab_and_runs_its_query() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "shop");

    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::OpenTable {
            database: "reporting".to_owned(),
            schema: "dbo".to_owned(),
            name: "Invoice".to_owned(),
        },
    );

    assert_eq!(
        executes(&sent),
        [TABLE_SQL],
        "one run of the SQL the tab generates"
    );
    let tab = app.tabs.active();
    assert_eq!(tab.title, "dbo.Invoice", "the tab is named for its table");
    assert_eq!(
        tab.table(),
        Some(&TableQuery::new("reporting", "dbo", "Invoice"))
    );
    assert_eq!(tab.editor.text, TABLE_SQL, "and shows the SQL it runs");
}

// the chips are only worth what they run: a value typed into a chip that never reaches the query
// leaves the rows of the unfiltered table on screen.
#[test]
fn apply_turns_the_chips_into_the_query_and_writes_it_into_the_editor() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "qty", "42");
    click_in_results(&mut app, &ctx, "Apply");

    let sql = "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] WHERE [qty] = 42;";
    assert_eq!(
        chips(&mut app)[0].value,
        "42",
        "the chip of the column whose header was clicked, typed into"
    );
    assert_eq!(executes(&sent), [sql]);
    assert_eq!(app.tabs.active().editor.text, sql);
}

// a value the query will not take must not reach the server: `qty = abc` is a syntax error typed
// into a box, and the rows on screen would say the query ran.
#[test]
fn a_filter_value_the_query_refuses_says_so_and_sends_nothing() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "qty", "abc");
    click_in_results(&mut app, &ctx, "Apply");

    assert!(no_run_sent(&sent), "the refused filter sends no run");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        names(&drawn, "filter on qty: abc is not a number"),
        "the reason is in the status line: {drawn:?}"
    );
}

// a header's `Filter on column` only opens the chip: running an empty value would ask the server
// for the whole table again, and the user would type into a box without the keyboard.
#[test]
fn a_header_filter_chip_takes_the_keyboard_and_runs_nothing() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let header = results_at(&mut app, &ctx, "qty");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(header));
    click_in_results(&mut app, &ctx, "Filter on column");

    assert_eq!(
        chips(&mut app),
        [Filter::new("qty", "int")],
        "the chip of the clicked column, with its type's default operator and no value"
    );
    assert_eq!(
        app.filter_focus,
        Some(0),
        "its value box takes the keyboard next frame"
    );
    assert!(no_run_sent(&sent), "and nothing runs yet");
}

// the value of the clicked cell is already known, so the chip runs at once: a chip the user still
// has to confirm leaves the rows they just rejected on screen.
#[test]
fn a_cell_filter_goes_in_and_runs_at_once() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let cell = results_at(&mut app, &ctx, "ada");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, "Filter on this value");

    assert_eq!(
        chips(&mut app),
        [Filter::on_value("naam", "nvarchar", Some("ada"), false)]
    );
    assert_eq!(
        executes(&sent),
        ["SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] WHERE [naam] = N'ada';"]
    );
}

// a NULL cell has no value to compare: an empty one instead of `IS NULL` asks the server for the
// rows with an empty name and keeps the NULLs out.
#[test]
fn a_filter_on_a_null_cell_asks_for_null() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let cell = results_at(&mut app, &ctx, "NULL");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, "Filter on this value");

    assert_eq!(
        executes(&sent),
        ["SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] WHERE [qty] IS NULL;"],
        "the NULL cell's own column, tested against NULL"
    );
}

// sorting a table tab is the server's job, because its query already trimmed the rows: the header
// click has to reach the query, and the next click has to turn the same column around.
#[test]
fn a_header_click_sorts_the_query_ascending_then_descending() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let header = results_at(&mut app, &ctx, "qty");
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    assert_eq!(
        executes(&sent),
        ["SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] ORDER BY [qty];"]
    );
    rows_of(&mut app, &events, rows());
    finish_query(&mut app, &events);

    let header = results_at(&mut app, &ctx, &format!("{} qty", icons::SORT_ASCENDING));
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    assert_eq!(
        executes(&sent),
        ["SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] ORDER BY [qty] DESC;"]
    );
}

// the arrow in a header is the order the query ran with: without it the user cannot tell which
// column the server sorted, and clicks another one to turn it around.
#[test]
fn the_grid_marks_the_column_its_table_query_sorts_on() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let header = results_at(&mut app, &ctx, "qty");
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    rows_of(&mut app, &events, rows());

    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, &format!("{} qty", icons::SORT_ASCENDING)),
        "the sorted column is marked: {drawn:?}"
    );
}

// typing over the SQL of a table tab makes it a free query tab: a bar left above those rows would
// write the generated SELECT back over what the user typed.
#[test]
fn typing_over_a_table_tabs_sql_takes_its_filter_bar_away() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "qty", "42");
    assert!(
        names(
            &frame_of(|ui| app.show_results(ui), &ctx, Vec::new()),
            "Apply"
        ),
        "a table tab shows its bar"
    );

    app.tabs.active().editor.set_text("SELECT 1;".to_owned());
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        app.tabs.active().table().is_none(),
        "the tab stopped browsing"
    );
    assert!(!names(&drawn, "Apply"), "and shows no bar: {drawn:?}");
}

// a table tab holds text, not documents: a `varchar` whose text is a JSON array is drawn as that text,
// and a column of the table that happens to be named `_id` is a column like any other — the grid only
// summarises and weakens when the tab is an Elasticsearch index.
#[test]
fn a_table_tab_draws_its_json_cell_as_text_and_its_id_column_as_a_value() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "shop");
    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::OpenTable {
            database: "reporting".to_owned(),
            schema: "dbo".to_owned(),
            name: "Invoice".to_owned(),
        },
    );
    sent_execute(&sent);
    rows_of(
        &mut app,
        &events,
        typed_set(
            &[("payload", "nvarchar"), ("_id", "int")],
            &[r#"[{"a":1}]"#, "7"],
        ),
    );
    finish_query(&mut app, &events);

    let drawn = frame_of(
        |ui| app.show_results(ui),
        &egui::Context::default(),
        Vec::new(),
    );
    assert!(
        names(&drawn, r#"[{"a":1}]"#),
        "the JSON of a table's varchar is drawn as the server sent it: {drawn:?}"
    );
    assert!(
        !names(&drawn, "1 a"),
        "nothing counts the items of a table's text: {drawn:?}"
    );

    let weak = egui::Context::default()
        .global_style()
        .visuals
        .weak_text_color();
    let painted = colored(|ui| app.show_results(ui));
    let text = painted
        .iter()
        .find_map(|(text, color)| (text == r#"[{"a":1}]"#).then_some(*color))
        .expect("the JSON cell is drawn");
    assert_ne!(text, weak, "a table's value is not drawn weak: {painted:?}");
    assert!(
        painted
            .iter()
            .any(|(value, color)| value == "7" && *color == text),
        "a table column named `_id` reads as the values beside it: {painted:?}"
    );
}
