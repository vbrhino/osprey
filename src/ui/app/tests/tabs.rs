use super::super::run::ANOTHER_RUNNING;
use super::super::view::{PIN, UNPIN};
use super::*;
use crate::store::tabs::SavedTab;

/// A tab as the store holds it.
fn saved(title: &str, sql: &str) -> SavedTab {
    SavedTab {
        title: title.to_owned(),
        sql: sql.to_owned(),
    }
}

/// The `Definition` the app sent, and the id its answer must carry.
fn sent_definition(sent: &Receiver<Command>) -> u64 {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Definition { request_id, .. } => Some(request_id),
            _ => None,
        })
        .expect("the app asks for the source")
}

// the tabs of the strip are the only way to another buffer: a strip the editor panel never draws
// leaves the other tabs unreachable.
#[test]
fn the_editor_draws_the_tab_strip_of_its_tabs() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.add();

    let drawn = texts(|ui| {
        app.show_editor(ui);
    });

    assert!(names(&drawn, "Query 1"), "{drawn:?}");
    assert!(names(&drawn, "Query 2"), "{drawn:?}");
}

// rows belong to the tab that ran the query: handing them to the tab on screen, or letting the
// status line follow the wrong tab, shows one tab's result as another's.
#[test]
fn rows_land_in_the_tab_that_ran_them_and_the_status_line_follows_them() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    app.tabs.add();

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.active().sets.is_empty(),
        "the tab on screen ran nothing"
    );
    app.tabs.select(0);
    assert_eq!(app.tabs.active().sets[0].row_count(), 3);

    app.tabs.select(1);
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        names(&drawn, "3 rows…"),
        "the running tab reports: {drawn:?}"
    );
}

// a tab the user closed has nowhere to put the rows still streaming in: leaving the query pointed
// at it sends them to a tab that is gone, or to the tab that took its place.
#[test]
fn closing_the_running_tab_drops_the_rows_that_come_after() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    app.tabs.add();
    app.tabs.close(0);

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    assert!(app.tabs.active().sets.is_empty(), "the rows found no tab");
}

// the one DB thread streams one query: a second run started from another tab would have two
// queries answering at once, and the editor gives no sign of the refusal without a status line.
#[test]
fn a_run_while_another_tab_runs_is_refused_and_said() {
    let (mut app, sent, _events) = app_on_test_channels();
    connected_query(&mut app, "SELECT 1");
    sent_execute(&sent);
    app.tabs.add();

    app.run("SELECT 2".to_owned());

    assert!(no_run_sent(&sent), "nothing goes to the worker");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, ANOTHER_RUNNING), "{drawn:?}");
}

// a pinned set is the result the user keeps to compare the next run against: pinning the slot that
// is not on screen, or clearing the pinned tabs with the next run, throws that comparison away.
#[test]
fn a_pinned_set_stays_a_result_tab_of_its_tab_through_the_next_run() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let pin = text_center(&ctx, |ui| app.show_results(ui), PIN);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(pin));
    assert_eq!(
        app.tabs.active().pinned.len(),
        1,
        "the pin button pinned the set on screen"
    );

    app.run("SELECT id FROM dbo.customers".to_owned());
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with(&format!("{PIN} Result 0"))),
        "the pinned set is still a result tab: {drawn:?}"
    );
}

// a pinned set the user cannot forget leaves tabs of sets that are gone stacked over the results:
// its close button has to take the pinned copy away.
#[test]
fn closing_a_pinned_result_tab_forgets_the_pinned_set() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 2, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);
    app.tabs.pin(0);

    let ctx = egui::Context::default();
    let close = text_center(&ctx, |ui| app.show_results(ui), UNPIN);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(close));

    assert!(app.tabs.active().pinned.is_empty(), "the set is forgotten");
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        !drawn
            .iter()
            .any(|text| text.starts_with(&format!("{PIN} "))),
        "and its tab is gone: {drawn:?}"
    );
}

// a definition is read next to the query that led to it: replacing the buffer, or titling the new
// tab after the query, loses what the user was typing.
#[test]
fn a_definition_answer_opens_a_new_tab_titled_after_the_object() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.request_definition("reporting", "dbo", "orders");
    let request_id = sent_definition(&sent);
    events
        .send(Event::Definition {
            request_id,
            text: "CREATE VIEW dbo.orders AS SELECT 1;".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.saved(),
        [
            saved("Query 1", "SELECT 1"),
            saved("orders", "CREATE VIEW dbo.orders AS SELECT 1;")
        ]
    );
}

// the tabs are the half-typed queries of the session: a store that holds them and an app that
// starts without reading them lose that work, and an app with no store still has to leave a buffer.
#[test]
fn the_app_starts_with_the_tabs_the_store_saved() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .save_tabs(&[saved("orders", "SELECT 1"), saved("lines", "SELECT 2")])
        .expect("tabs saved");

    let (app, _sent, _events) = app_on_channels(Some(store), None);

    assert_eq!(
        app.tabs.saved(),
        [saved("orders", "SELECT 1"), saved("lines", "SELECT 2")]
    );
}

// a window that closes without writing its tabs leaves the next one with empty buffers: the exit
// is the last moment the user's typing still exists.
#[test]
fn on_exit_saves_the_open_tabs() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().editor.set_text("SELECT 1".to_owned());
    app.tabs.add();
    app.tabs.active().editor.set_text("SELECT 2".to_owned());

    eframe::App::on_exit(&mut app, None);

    assert_eq!(
        store(&app).tabs().expect("the saved tabs"),
        [saved("Query 1", "SELECT 1"), saved("Query 2", "SELECT 2")]
    );
}

// the tabs change with every keystroke: writing them every frame pays a store round trip per
// frame, and never writing them loses the work of a window that dies without an exit.
#[test]
fn the_open_tabs_reach_the_store_after_the_interval_and_only_when_they_changed() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.save_tabs_when_due();
    assert!(
        store(&app).tabs().expect("tabs").is_empty(),
        "the interval has not passed: nothing written"
    );

    app.tabs_saved = Instant::now() - Duration::from_secs(31);
    app.save_tabs_when_due();
    assert_eq!(
        store(&app).tabs().expect("tabs"),
        [saved("Query 1", "SELECT 1")],
        "a changed buffer is written"
    );

    store(&app)
        .save_tabs(&[saved("keepme", "")])
        .expect("keepme");
    app.tabs_saved = Instant::now() - Duration::from_secs(31);
    app.save_tabs_when_due();
    assert_eq!(
        store(&app).tabs().expect("tabs"),
        [saved("keepme", "")],
        "tabs the store already has are not written again"
    );
}

// cell offsets are u32: a chunk that no longer fits the arena has to fail the query in the tab
// that ran it, not wrap the offset and hand its grid garbage. Fills a 4 GiB arena: run with
// `cargo test -- --ignored`.
#[test]
#[ignore = "fills a 4 GiB arena"]
fn a_result_too_large_fails_the_query_in_its_tab() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT blob FROM t");
    let limit = u32::MAX as usize;
    let block = "x".repeat(1 << 26);
    let mut full = chunk(1, 0, "");
    full.push_cell(|text| {
        text.reserve(limit);
        while text.len() < limit {
            let rest = limit - text.len();
            text.push_str(&block[..block.len().min(rest)]);
        }
        true
    })
    .unwrap();

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: full,
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.tabs.active().status, Status::Running { rows: 1 });

    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 1, "y"),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("result too large".to_owned())
    );
    assert_eq!(app.tabs.active().sets[0].text_bytes(), limit);
    assert_eq!(app.tabs.active().sets[0].row_count(), 1);

    // the worker never learns of the UI-side failure: its last chunks and its QueryDone arrive
    // under the same id and may not reopen or relabel the query.
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 1, "z"),
        })
        .unwrap();
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_secs(3),
            total_rows: 2,
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("result too large".to_owned())
    );
    assert_eq!(app.tabs.active().sets[0].row_count(), 1);
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "result too large"), "{drawn:?}");
}
