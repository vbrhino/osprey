use std::cell::RefCell;
use std::path::PathBuf;

use super::super::events::set_at;
use super::super::export::{CLOSE, COPY, COPY_MAX_ROWS, Dialog, EXPORT, Export, export_name};
use super::*;
use crate::model::copy_as::CopyAs;
use crate::model::export::{ExportOptions, Format};
use crate::model::format::{DateFormat, NumberFormat};
use crate::ui::icons;

thread_local! {
    // what the fake save dialog was asked for: the format and the name suggested for it
    static DIALOG_ASKS: RefCell<Vec<(Format, String)>> = const { RefCell::new(Vec::new()) };

    // the path the fake save dialog hands back; none of it is a dialog the user closed
    static DIALOG_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

fn fake_dialog(format: Format, name: &str) -> Option<PathBuf> {
    DIALOG_ASKS.with(|asks| asks.borrow_mut().push((format, name.to_owned())));
    DIALOG_PATH.with(|path| path.borrow().clone())
}

/// The app's save dialog replaced by the fake one, which hands back `path`.
fn save_to(app: &mut App, path: PathBuf) {
    DIALOG_PATH.with(|held| *held.borrow_mut() = Some(path));
    app.dialog = Dialog {
        save_file: fake_dialog,
    };
}

/// What the fake save dialog was asked for by this test.
fn dialog_asks() -> Vec<(Format, String)> {
    DIALOG_ASKS.with(|asks| asks.borrow().clone())
}

/// A two-column, two-row set whose cells all hold different text.
fn sample_set() -> Arc<ResultSet> {
    let mut set = ResultSet::new(columns(2));
    for value in ["one", "two", "three", "four"] {
        set.push_cell(|text| {
            text.push_str(value);
            true
        })
        .unwrap();
    }
    Arc::new(set)
}

/// The CSV `sample_set` writes: its header and both rows.
const SAMPLE_CSV: &str = "c0,c1\r\none,two\r\nthree,four\r\n";

/// The text a frame asked the platform to copy.
fn copied(mut output: egui::FullOutput) -> String {
    output.textures_delta.clear();
    output
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// The text the copy menu of `app` puts on the clipboard for set 0 in `format`.
fn copy_of(app: &mut App, format: Format) -> String {
    let ctx = egui::Context::default();
    copied(ctx.run_ui(window_input(Vec::new()), |ui| {
        app.copy_set(ui.ctx(), format);
    }))
}

/// A file in the temporary directory, named so no other test writes to it.
fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("osprey-{}-{name}", std::process::id()))
}

/// Waits for the export thread to answer, and fails the test if it never does.
fn await_export(app: &mut App, wanted: impl Fn(&Export) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !app.export.as_ref().is_some_and(&wanted) {
        app.drain_exports();
        if Instant::now() >= deadline {
            panic!("the export thread never answered");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The text the cell viewer draws.
fn viewer(app: &mut App) -> Vec<String> {
    texts(|ui| app.show_cell_viewer(ui))
}

/// One frame of the results of `app` in `ctx`, then the centre of `wanted` in that same context.
fn results_at(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    text_center(ctx, |ui| app.show_results(ui), wanted)
}

// a dialog that suggests result-1.csv for the second set, or an extension the format never writes,
// leaves the user with a file they did not ask for.
#[test]
fn the_export_dialog_is_offered_the_set_number_and_the_format_extension() {
    for format in Format::ALL {
        assert_eq!(
            export_name(1, format),
            format!("result-2.{}", format.extension()),
            "the second set in {}",
            format.label()
        );
    }
}

/// The label the export menu button is drawn with: its icon, the word, the caret of its dropdown.
fn export_menu_label() -> String {
    format!("{} {EXPORT} {}", icons::EXPORT, icons::CARET_DOWN)
}

/// The label the copy menu button is drawn with.
fn copy_menu_label() -> String {
    format!("{} {COPY} {}", icons::COPY, icons::CARET_DOWN)
}

// a menu entry that never reaches the app is decoration: the user picks Export → CSV and no file
// is written, and a test that reached the native dialog would block on a window nobody clicks.
#[test]
fn the_export_menu_lists_every_format_and_a_click_exports_through_the_dialog() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    let path = temp_file("P-14-menu.csv");
    save_to(&mut app, path.clone());

    let ctx = egui::Context::default();
    let menu = results_at(&mut app, &ctx, &export_menu_label());
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(menu));
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    for format in Format::ALL {
        assert!(
            names(&drawn, format.label()),
            "{} is an entry of the export menu: {drawn:?}",
            format.label()
        );
    }

    let csv = text_center(&ctx, |ui| app.show_results(ui), Format::Csv.label());
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(csv));
    assert!(
        dialog_asks()
            .iter()
            .any(|(asked, name)| *asked == Format::Csv && name == "result-1.csv"),
        "the click asked the seam for result-1.csv"
    );
    await_export(&mut app, |export| {
        matches!(export, Export::Done { .. } | Export::Failed(_))
    });
    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(written, SAMPLE_CSV, "the clicked format wrote the set");
}

// the copy menu is how a set reaches the clipboard from the toolbar: a button drawn without its
// icon, or a menu that opens on nothing, leaves the user with Export and nothing to paste.
#[test]
fn the_copy_menu_is_drawn_with_its_icon_and_a_click_copies_the_format() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];

    let ctx = egui::Context::default();
    let menu = results_at(&mut app, &ctx, &copy_menu_label());
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(menu));
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    for format in Format::ALL {
        assert!(
            names(&drawn, format.label()),
            "{} is an entry of the copy menu: {drawn:?}",
            format.label()
        );
    }

    let csv = text_center(&ctx, |ui| app.show_results(ui), Format::Csv.label());
    let output = ctx.run_ui(window_input(press_and_release(csv)), |ui| {
        app.show_results(ui)
    });
    assert_eq!(
        copied(output),
        copy_of(&mut app, Format::Csv),
        "the clicked entry put the set on the clipboard"
    );
}

// a frame that answered both menus would otherwise copy the set and never write the file the user
// picked last.
#[test]
fn an_export_asked_for_in_the_same_frame_as_a_copy_wins() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    save_to(&mut app, temp_file("P-14-both.csv"));

    let ctx = egui::Context::default();
    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        app.apply_asks(ui.ctx(), Some(Format::Csv), Some(Format::Markdown));
    });
    assert_eq!(copied(output), "", "the copy was not carried out");
    assert!(
        matches!(app.export, Some(Export::Running)),
        "the export was"
    );
    await_export(&mut app, |export| matches!(export, Export::Done { .. }));
    let _ = std::fs::remove_file(temp_file("P-14-both.csv"));
}

// an INSERT export of a query that reads one table, naming [dbo].[export] instead, writes the rows
// back to a table the user never queried.
#[test]
fn an_insert_names_the_table_the_query_reads() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    for (sql, table) in [
        ("SELECT * FROM orders", "orders"),
        ("SELECT TOP (1000) * FROM [dbo].[orders];", "[dbo].[orders]"),
        ("select * from Person.Person", "Person.Person"),
        (
            "SELECT * FROM orders JOIN lines ON lines.id = orders.id",
            "orders",
        ),
        ("SELECT * FROM #tmp", "#tmp"),
        ("SELECT * FROM orders AS a", "orders"),
        ("SELECT * FROM orders -- from lines\nWHERE a = 1", "orders"),
        ("SELECT * FROM orders WHERE c = 'from y'", "orders"),
    ] {
        app.query_sql = Some(sql.to_owned());
        let copied = copy_of(&mut app, Format::Insert);
        assert!(
            copied.contains(&format!("INSERT INTO {table} (")),
            "{sql} inserts into {table}: {copied}"
        );
    }
}

// an INSERT that guesses a table from anything but a single SELECT with one FROM names a table the
// rows never came from.
#[test]
fn an_insert_names_the_fallback_for_any_other_query() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    for sql in [
        None,
        Some("SELECT 1"),
        Some("SELECT * FROM (SELECT 1) x"),
        Some("SELECT a FROM x WHERE b IN (SELECT c FROM y)"),
        Some("INSERT INTO t SELECT * FROM x"),
        Some("SELECT * FROM x\nGO\nSELECT * FROM y"),
        Some("SELECT * FROM [s]."),
        Some("SELECT * FROM"),
        Some("WITH x AS (SELECT 1) SELECT * FROM orders"),
    ] {
        app.query_sql = sql.map(str::to_owned);
        let copied = copy_of(&mut app, Format::Insert);
        assert!(
            copied.contains("INSERT INTO [dbo].[export] ("),
            "{sql:?} names no table: {copied}"
        );
    }
}

// an export thread handed the wrong table, or no table at all, writes INSERTs into a table the
// rows never came from; the copy path naming it correctly says nothing about the file.
#[test]
fn an_insert_export_names_the_table_in_the_file_it_writes() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];

    for (sql, table) in [
        (Some("SELECT * FROM orders"), "orders"),
        (None, "[dbo].[export]"),
    ] {
        app.query_sql = sql.map(str::to_owned);
        let name = format!(
            "P-14-insert-{}.sql",
            table.replace("[", "").replace("]", "")
        );
        let path = temp_file(&name);
        app.write_export(&egui::Context::default(), Format::Insert, path.clone());
        await_export(&mut app, |export| matches!(export, Export::Done { .. }));
        let written = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = std::fs::remove_file(&path);
        assert!(
            written.contains(&format!("INSERT INTO {table} (")),
            "{sql:?} inserts into {table} in the file: {written}"
        );
    }
}

// an export that never reports back leaves the status line on "exporting…" forever: the user cannot
// tell a written file from a thread that died.
#[test]
fn an_export_writes_the_set_on_its_thread_and_names_the_file_in_the_status_line() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.query_sql = Some("SELECT * FROM orders".to_owned());
    let path = temp_file("P-14-export.csv");

    app.write_export(&egui::Context::default(), Format::Csv, path.clone());
    let while_running = texts(|ui| app.show_status(ui));
    assert!(
        names(&while_running, "exporting…"),
        "the status line waits on the thread: {while_running:?}"
    );

    await_export(&mut app, |export| matches!(export, Export::Done { .. }));
    let Some(Export::Done { rows, path: to }) = app.export.as_ref() else {
        panic!("the export reports the file it wrote");
    };
    assert_eq!(to, &path);
    assert_eq!(*rows, 2, "every row of the set");
    let done = texts(|ui| app.show_status(ui));
    assert!(
        done.iter()
            .any(|text| text == &format!("exported 2 rows to {}", path.display())),
        "the status line names the file: {done:?}"
    );
    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(written, SAMPLE_CSV, "the file holds the whole set");
}

// the menu's options must reach the file: an options struct the export thread never sees leaves
// the checkboxes decorative. BOM, NULL token and formula guard all land in one written file.
#[test]
fn the_export_options_reach_the_written_file() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let mut set = ResultSet::new(columns(2));
    for value in [Some("=1+1"), None] {
        set.push_cell(|text| match value {
            Some(value) => {
                text.push_str(value);
                true
            }
            None => false,
        })
        .unwrap();
    }
    app.tabs.active().sets = vec![Arc::new(set)];
    app.export_options = ExportOptions {
        null_token: "NULL".to_owned(),
        bom: true,
        formula_guard: true,
        typed: false,
    };
    let path = temp_file("A-19-options.csv");

    app.write_export(&egui::Context::default(), Format::Csv, path.clone());
    await_export(&mut app, |export| matches!(export, Export::Done { .. }));
    let written = std::fs::read(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(written, b"\xEF\xBB\xBFc0,c1\r\n'=1+1,NULL\r\n");
}

// an export of the set the user is looking at, while the query returned several, has to take the
// rows of that set and not the first ones.
#[test]
fn exporting_the_second_of_two_sets_writes_the_second_set() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![
        Arc::new(chunk(1, 2, "first")),
        Arc::new(chunk(1, 3, "second")),
    ];
    let path = temp_file("P-14-second.csv");

    app.tab = ResultsTab::Set(1);
    app.write_export(&egui::Context::default(), Format::Csv, path.clone());
    await_export(&mut app, |export| matches!(export, Export::Done { .. }));
    let Some(Export::Done { rows, .. }) = app.export else {
        panic!("the export reports the rows it wrote");
    };
    assert_eq!(rows, 3, "the rows of the second set");
    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(written, "c0\r\nsecond\r\nsecond\r\nsecond\r\n");
}

// an export whose file cannot be created has to say why: a status line stuck on "exporting…"
// promises a file that will never be there.
#[test]
fn an_export_that_cannot_write_says_why() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    let path = std::env::temp_dir()
        .join("osprey-no-such-directory")
        .join("result-1.csv");

    app.write_export(&egui::Context::default(), Format::Csv, path);
    await_export(&mut app, |export| matches!(export, Export::Failed(_)));
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("export failed") && text.contains("no-such-directory")),
        "the reason reaches the status line: {drawn:?}"
    );
}

// a copy that takes only the first row, or nothing at all, is how a user ends up pasting a result
// that is not the one on screen; a failure that outlives the copy that fixed it keeps saying so.
#[test]
fn a_copy_puts_the_whole_set_on_the_clipboard_and_forgets_an_earlier_failure() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.copy_error = Some("the set is not on the clipboard".to_owned());
    assert_eq!(copy_of(&mut app, Format::Csv), SAMPLE_CSV);
    assert_eq!(app.copy_error, None, "a copy that worked says nothing");
}

// pasting a hundred thousand rows hangs the clipboard: above the guard the app points at Export
// instead of trying.
#[test]
fn a_copy_above_the_guard_asks_for_an_export_instead() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![Arc::new(chunk(1, COPY_MAX_ROWS + 1, "x"))];
    assert_eq!(
        copy_of(&mut app, Format::Csv),
        "",
        "nothing reaches the clipboard"
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("export the set instead")),
        "{drawn:?}"
    );
}

// a guard that counts the boundary row as too many refuses a set the clipboard would take.
#[test]
fn a_copy_of_exactly_the_guarded_number_of_rows_still_copies() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![Arc::new(chunk(1, COPY_MAX_ROWS, "x"))];
    let copied = copy_of(&mut app, Format::Csv);
    assert_eq!(
        copied.lines().count(),
        COPY_MAX_ROWS + 1,
        "header and every row"
    );
    assert_eq!(app.copy_error, None);
}

// a pinned set is a result tab of its own: taking the tab's live set for its slot copies rows the
// user never pinned.
#[test]
fn copying_from_a_pinned_result_tab_copies_the_pinned_set() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![Arc::new(chunk(1, 2, "first"))];
    app.tabs.pin(0);
    app.tabs.active().sets = vec![Arc::new(chunk(1, 3, "second"))];

    app.tab = ResultsTab::Pinned(0);

    assert_eq!(copy_of(&mut app, Format::Csv), "c0\r\nfirst\r\nfirst\r\n");
}

// the viewer of a pinned result tab shows a cell of the pinned set: a slot index counted from the
// tab's live sets shows another set's cell, or none at all.
#[test]
fn the_viewer_of_a_pinned_result_tab_shows_a_cell_of_the_pinned_set() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![Arc::new(chunk(1, 2, "first"))];
    app.tabs.pin(0);
    app.tabs.active().sets = vec![Arc::new(chunk(1, 2, "live"))];
    app.cell = vec![None, Some(Selection { row: 1, col: 0 })];

    app.tab = ResultsTab::Pinned(0);
    let drawn = viewer(&mut app);

    assert!(names(&drawn, "first"), "the pinned cell: {drawn:?}");
    assert!(!names(&drawn, "live"), "not the live set: {drawn:?}");
}

// one selection shared by every set shows a cell of "Result 1" while the grid draws "Result 2".
#[test]
fn a_click_selects_the_cell_of_the_set_on_screen() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![
        Arc::new(chunk(2, 1, "left")),
        Arc::new(chunk(2, 1, "right")),
    ];
    app.cell = vec![Some(Selection { row: 0, col: 1 }), None];
    app.tab = ResultsTab::Set(1);

    let ctx = egui::Context::default();
    let at = results_at(&mut app, &ctx, "right");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
    assert_eq!(
        app.cell[1],
        Some(Selection { row: 0, col: 0 }),
        "the clicked cell is the second set's"
    );
    assert_eq!(
        app.cell[0],
        Some(Selection { row: 0, col: 1 }),
        "the other set keeps its own cell"
    );
}

// the viewer shows what the grid hands back: a selection pointing at a row the set does not have
// would show a cell that is not there, and a panel with no way out covers the results.
#[test]
fn the_viewer_shows_the_cell_the_grid_handed_back_and_close_forgets_it() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.cell = vec![Some(Selection { row: 1, col: 0 })];

    let drawn = viewer(&mut app);
    assert!(names(&drawn, "c0"), "the column is named: {drawn:?}");
    assert!(names(&drawn, "three"), "the value is shown: {drawn:?}");

    let ctx = egui::Context::default();
    let close = text_center(&ctx, |ui| app.show_cell_viewer(ui), CLOSE);
    frame_of(
        |ui| app.show_cell_viewer(ui),
        &ctx,
        press_and_release(close),
    );
    assert_eq!(app.cell[0], None, "close takes the cell away");
    assert!(viewer(&mut app).is_empty(), "and the panel with it");

    app.cell[0] = Some(Selection { row: 9, col: 0 });
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert_eq!(app.cell[0], None, "a cell the set does not have is dropped");
}

// the viewer of a search hit's match cell must not show the control markers that mark the match.
#[test]
fn the_viewer_shows_a_match_cell_without_markers() {
    use crate::es::console::{EsRequest, Method};
    let req = EsRequest {
        method: Method::Get,
        path: "/orders/_search".to_owned(),
        body: None,
    };
    let hits = serde_json::json!({"hits": {"hits": [
        {"_index": "orders", "_id": "1", "_source": {"note": "paid"},
         "highlight": {"note": ["\u{E000}paid\u{E001} in full"]}}
    ]}});
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = crate::es::reply::shape(&req, &hits)
        .into_iter()
        .map(std::sync::Arc::new)
        .collect();
    app.cell = vec![Some(Selection { row: 0, col: 0 })];

    let drawn = viewer(&mut app);
    assert!(names(&drawn, "note: paid in full"), "{drawn:?}");
    assert!(
        drawn
            .iter()
            .all(|text| !text.contains(['\u{E000}', '\u{E001}'])),
        "{drawn:?}"
    );
}

// a cell of the query before is a row of a set that is gone, and a copy failure of that query keeps
// saying so over a result that copied fine.
#[test]
fn a_new_query_forgets_the_cells_and_the_copy_failure() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.cell = vec![Some(Selection { row: 1, col: 1 })];
    app.copy_error = Some("the set is not on the clipboard".to_owned());

    connected_query(&mut app, "SELECT * FROM orders");
    assert!(app.cell.is_empty(), "a new query starts without cells");
    assert_eq!(app.copy_error, None, "and without a copy failure");
}

/// The text Copy as `kind` of column `col` puts on the clipboard for set 0.
fn copy_as_of(app: &mut App, kind: CopyAs, col: usize) -> String {
    let ctx = egui::Context::default();
    copied(ctx.run_ui(window_input(Vec::new()), |ui| {
        app.copy_set_as(ui.ctx(), kind, col);
    }))
}

// the Copy as menu reading the wrong column, or ignoring the clicked one, pastes values of another
// column; a stale error would keep saying the copy failed.
#[test]
fn copy_as_in_list_reads_the_clicked_column() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.copy_error = Some("the set is not on the clipboard".to_owned());
    assert_eq!(
        copy_as_of(&mut app, CopyAs::InList, 1),
        "IN (N'two', N'four')"
    );
    assert_eq!(app.copy_error, None);
}

// above the guard a huge set would be built on the UI thread: Copy as must refuse like Copy does.
#[test]
fn copy_as_above_the_guard_copies_nothing_and_says_why() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![Arc::new(chunk(1, COPY_MAX_ROWS + 1, "x"))];
    assert_eq!(copy_as_of(&mut app, CopyAs::Insert, 0), "");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("export the set instead")),
        "{drawn:?}"
    );
}

// an INSERT copied from the grid names the table of the query, like the Copy menu does.
#[test]
fn copy_as_insert_names_the_table_of_the_query() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.query_sql = Some("SELECT * FROM orders".to_owned());
    assert!(copy_as_of(&mut app, CopyAs::Insert, 0).starts_with("INSERT INTO orders ("));
}

// an export that reads the live set instead of the one it started with writes the rows that
// arrive while the file is being written, and reports a count the file does not match.
#[test]
fn rows_arriving_during_an_export_stay_out_of_the_file() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    let path = temp_file("T-12-arriving.csv");
    let before = Arc::clone(&app.tabs.active().sets[0]);

    app.write_export(&egui::Context::default(), Format::Csv, path.clone());
    let arriving = chunk(2, 3, "late");
    set_at(app.tabs.active(), 0).append(arriving).unwrap();
    assert!(
        !Arc::ptr_eq(&app.tabs.active().sets[0], &before),
        "appending to a shared set copies it"
    );
    assert_eq!(before.row_count(), 2, "the shared set kept its rows");
    await_export(&mut app, |export| matches!(export, Export::Done { .. }));

    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(
        written, SAMPLE_CSV,
        "the file holds the rows it started with"
    );
    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        5,
        "the live set grew"
    );
}

// a pinned set that grows with the live set it was pinned from shows rows the user never pinned:
// appending to a shared set must copy it first.
#[test]
fn rows_appended_to_a_pinned_set_stay_out_of_the_pin() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![sample_set()];
    app.tabs.pin(0);

    set_at(app.tabs.active(), 0)
        .append(chunk(2, 3, "late"))
        .unwrap();

    assert_eq!(app.tabs.active().pinned[0].1.row_count(), 2);
    assert_eq!(app.tabs.active().sets[0].row_count(), 5);
}

/// A `bigint`, a `date` and a `varchar` of one row, all holding text a format could dress up.
fn dressed_set() -> Arc<ResultSet> {
    let columns = [("n", "bigint"), ("day", "date"), ("note", "nvarchar")]
        .map(|(name, type_name)| ColumnMeta {
            name: name.to_owned(),
            type_name: type_name.to_owned(),
        })
        .to_vec();
    let mut set = ResultSet::new(columns);
    for value in ["1234567", "2026-11-16", "1234.5"] {
        set.push_cell(|text| {
            text.push_str(value);
            true
        })
        .unwrap();
    }
    Arc::new(set)
}

// a grid format that leaked into the other copy paths or into a file would hand the user a number
// their spreadsheet cannot read: only the grid and the plain copy dress a cell up.
#[test]
fn copy_as_insert_and_the_json_export_keep_the_canonical_text_under_grid_formats() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets = vec![dressed_set()];
    let path = temp_file("Y-30-canonical.json");
    save_to(&mut app, path.clone());

    let insert = copy_of(&mut app, Format::Insert);
    let json = copy_of(&mut app, Format::Json);
    let copied_as: Vec<String> = CopyAs::ALL
        .map(|kind| copy_as_of(&mut app, kind, 0))
        .to_vec();

    app.preferences.numbers = NumberFormat::Dot;
    app.preferences.dates = DateFormat::DayMonthYear;
    let ctx = egui::Context::default();
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, "1.234.567") && names(&drawn, "16/11/2026"),
        "the grid itself draws the chosen formats: {drawn:?}"
    );

    assert_eq!(
        copy_of(&mut app, Format::Insert),
        insert,
        "Copy as INSERT writes the text the server sent"
    );
    assert_eq!(
        copy_of(&mut app, Format::Json),
        json,
        "Copy as JSON writes the text the server sent"
    );
    for (kind, copied) in CopyAs::ALL.iter().zip(&copied_as) {
        assert_eq!(
            copy_as_of(&mut app, *kind, 0),
            *copied,
            "`Copy as {}` writes the text the server sent",
            kind.label()
        );
    }

    let menu = results_at(&mut app, &ctx, &export_menu_label());
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(menu));
    let entry = text_center(&ctx, |ui| app.show_results(ui), Format::Json.label());
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(entry));
    await_export(&mut app, |export| {
        matches!(export, Export::Done { .. } | Export::Failed(_))
    });
    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(written, json, "and so does the JSON file");
}
