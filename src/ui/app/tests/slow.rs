use super::sort::rows_of;
use super::table_tabs::{click_in_results, typed_set};
use super::*;
use crate::sql::slow::{IndexLeads, TableFacts};
use crate::ui::run_gate::{DONT_ASK, RUN_ANYWAY};

/// The sort these tests click: the table tab's query, ordered on `qty`.
const SORT_SQL: &str = "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] ORDER BY [qty];";

/// The rows the table tab's first run answers with: a text column and a number column.
fn grid_rows() -> ResultSet {
    typed_set(
        &[("naam", "nvarchar"), ("qty", "int")],
        &["ada", "3", "bo", ""],
    )
}

/// A table of `rows` rows whose only usable index leads with `columns`.
fn facts(rows: u64, columns: &[&str]) -> TableFacts {
    TableFacts {
        rows: Some(rows),
        leads: IndexLeads {
            columns: columns.iter().map(|column| (*column).to_owned()).collect(),
            columnstore: false,
        },
    }
}

/// Asks the tree to open a table tab; what that asks the server for stays on the channel.
fn open_table(app: &mut App, name: &str) {
    app.apply_explorer_action(
        APP_PROFILE,
        ExplorerAction::OpenTable {
            database: "reporting".to_owned(),
            schema: "dbo".to_owned(),
            name: name.to_owned(),
        },
    );
}

/// Takes everything off the channel and gives the id the table tab asked its facts under.
fn facts_request(sent: &Receiver<Command>) -> u64 {
    let mut asked = None;
    for command in sent.try_iter() {
        if let Command::SlowFacts { request_id, .. } = command {
            asked = Some(request_id);
        }
    }
    asked.expect("an opened table tab asks what its table holds")
}

/// Answers the facts a table tab asked for, and lets the app take them.
fn answer_facts(app: &mut App, events: &Sender<Event>, request_id: u64, facts: TableFacts) {
    events
        .send(Event::SlowFacts {
            request_id,
            facts: Box::new(facts),
        })
        .unwrap();
    app.drain_events();
}

/// A table tab on screen with its rows: `rows` rows, its only index leading with `columns`.
fn tab_with_facts(
    app: &mut App,
    sent: &Receiver<Command>,
    events: &Sender<Event>,
    rows: u64,
    columns: &[&str],
) {
    connect_to(app, "example.test", "shop");
    open_table(app, "Invoice");
    let request_id = facts_request(sent);
    rows_of(app, events, grid_rows());
    finish_query(app, events);
    answer_facts(app, events, request_id, facts(rows, columns));
}

/// A table tab whose rows are on screen and whose facts the server refused.
fn tab_without_facts(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    connect_to(app, "example.test", "shop");
    open_table(app, "Invoice");
    let request_id = facts_request(sent);
    rows_of(app, events, grid_rows());
    finish_query(app, events);
    events
        .send(Event::SlowFactsFailed {
            request_id,
            message: "the server refuses".to_owned(),
        })
        .unwrap();
    app.drain_events();
}

/// The text the open dialog draws: a fresh area is laid out on the frame after the one that
/// opened it, so the frame that shows it is the second one.
fn dialog_texts(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    frame_of(|ui| app.show_confirm(ui), ctx, Vec::new());
    frame_of(|ui| app.show_confirm(ui), ctx, Vec::new())
}

/// Answers the open dialog by pressing `wanted`.
fn answer(app: &mut App, ctx: &egui::Context, wanted: &str) {
    dialog_texts(app, ctx);
    let at = text_center(ctx, |ui| app.show_confirm(ui), wanted);
    frame_of(|ui| app.show_confirm(ui), ctx, press_and_release(at));
}

/// Clicks the results header `wanted`, after the frame that draws it.
fn click_header(app: &mut App, ctx: &egui::Context, wanted: &str) {
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    let at = text_center(ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), ctx, press_and_release(at));
}

/// Whether the app has a question open.
fn asking(app: &mut App) -> bool {
    app.confirm.is_some()
}

/// How many fact readings are on the channel, which takes them off it.
fn facts_asked(sent: &Receiver<Command>) -> usize {
    sent.try_iter()
        .filter(|command| matches!(command, Command::SlowFacts { .. }))
        .count()
}

// one click on a column header of a two-million-row table is a sort the server has to read the
// whole table for: without the question the user only learns that when the grid stops answering.
#[test]
fn a_sort_over_a_big_table_no_index_leads_asks_and_cancel_sends_nothing() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_facts(&mut app, &sent, &events, 2_000_000, &["naam"]);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");

    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the sort is asked about")
            .dialog
            .kind(),
        ConfirmKind::Slow,
        "the question says what it asks"
    );
    let drawn = dialog_texts(&mut app, &ctx);
    assert!(drawn.iter().any(|text| text.contains("[qty]")), "{drawn:?}");
    assert!(
        drawn.iter().any(|text| text.contains("2.0M rows")),
        "{drawn:?}"
    );
    assert!(no_run_sent(&sent), "the sort waits for the answer");

    answer(&mut app, &ctx, "Cancel");
    assert!(!asking(&mut app), "the answered dialog is gone");
    assert!(no_run_sent(&sent), "and a cancelled sort sends nothing");
}

// the answer that lets the run go has to be the one that sends it: a `Confirm` label on a read the
// user never wrote, or a `Run anyway` that sends nothing, leaves the sort unrun after the yes.
#[test]
fn run_anyway_sends_the_sort_the_dialog_named() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_facts(&mut app, &sent, &events, 2_000_000, &["naam"]);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    let drawn = dialog_texts(&mut app, &ctx);
    assert!(names(&drawn, RUN_ANYWAY), "{drawn:?}");

    answer(&mut app, &ctx, RUN_ANYWAY);
    assert_eq!(sent_execute(&sent).0, SORT_SQL, "the sort goes out");
}

// the checkbox is how a user stops being asked about a table they sort every day: a tick that is
// dropped asks again on the next click, and one kept for the whole app stops asking about the
// tables beside it.
#[test]
fn the_checkbox_stops_asking_about_that_table_and_only_that_table() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_facts(&mut app, &sent, &events, 2_000_000, &["naam"]);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    answer(&mut app, &ctx, DONT_ASK);
    answer(&mut app, &ctx, RUN_ANYWAY);
    assert_eq!(sent_execute(&sent).0, SORT_SQL);
    rows_of(&mut app, &events, grid_rows());
    finish_query(&mut app, &events);

    click_header(&mut app, &ctx, &format!("{} qty", icons::SORT_ASCENDING));
    assert!(!asking(&mut app), "the next sort is not asked about");
    assert_eq!(
        sent_execute(&sent).0,
        "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice] ORDER BY [qty] DESC;",
        "and it runs"
    );

    rows_of(&mut app, &events, grid_rows());
    finish_query(&mut app, &events);

    open_table(&mut app, "Orders");
    let request_id = facts_request(&sent);
    rows_of(&mut app, &events, grid_rows());
    finish_query(&mut app, &events);
    answer_facts(&mut app, &events, request_id, facts(2_000_000, &["naam"]));
    click_in_results(&mut app, &ctx, "qty");
    assert!(
        asking(&mut app),
        "the other table of the same connection is still asked about"
    );
}

// a table under the threshold, and a column an index leads with, are the clicks that are free: a
// guard that asks there trains the user to press Run anyway without reading.
#[test]
fn a_small_table_or_an_indexed_column_sorts_without_asking() {
    for (rows, columns) in [(999_999, &["naam"][..]), (2_000_000, &["qty"][..])] {
        let (mut app, sent, events) = app_on_test_channels();
        tab_with_facts(&mut app, &sent, &events, rows, columns);

        let ctx = egui::Context::default();
        click_in_results(&mut app, &ctx, "qty");

        assert!(!asking(&mut app), "{rows} rows, {columns:?}: no question");
        assert_eq!(sent_execute(&sent).0, SORT_SQL, "the sort goes out");
    }
}

// the facts are metadata, one reading per opened tab: read per click they sit in front of every
// sort, and a tab that never got them runs unasked instead of guessing.
#[test]
fn the_facts_are_read_once_per_tab_and_never_per_click() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_facts(&mut app, &sent, &events, 2_000_000, &["id"]);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    answer(&mut app, &ctx, "Cancel");
    click_in_results(&mut app, &ctx, "naam");
    answer(&mut app, &ctx, "Cancel");

    assert_eq!(facts_asked(&sent), 0, "no click asked for the facts again");

    open_table(&mut app, "Orders");
    assert_eq!(
        facts_asked(&sent),
        1,
        "a second table tab asks once for its own"
    );
}

// a server that will not say how big a table is, or how it is indexed, gets no question: the guard
// protects the server, it does not hold a click hostage over a fact it does not have.
#[test]
fn a_table_whose_facts_cannot_be_read_sorts_without_asking() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_without_facts(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");

    assert!(!asking(&mut app), "no facts: no question");
    assert_eq!(sent_execute(&sent).0, SORT_SQL);
}

// the question names the database of the table its facts came from, not the one the connection
// happens to be in: another name sends the user looking at the wrong table.
#[test]
fn the_question_names_its_table_and_its_database() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_facts(&mut app, &sent, &events, 2_000_000, &["naam"]);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");

    let drawn = dialog_texts(&mut app, &ctx);
    assert!(names(&drawn, "Database: reporting"), "{drawn:?}");
    assert!(
        names(&drawn, "This may run long"),
        "the question says what it asks: {drawn:?}"
    );
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("[reporting].[dbo].[Invoice]")),
        "the body names the table: {drawn:?}"
    );
}
