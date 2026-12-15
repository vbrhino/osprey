use super::super::export::{COPY, EXPORT};
use super::super::plan_compare::CLOSE_COMPARE;
use super::*;
use crate::ui::icons;
use crate::ui::plan_view::{DIFFERS, NO_DIFFERENCES};

/// A showplan document of one statement: `op` over `object`, one batch.
fn showplan(statement: &str, op: &str, object: &str) -> String {
    format!(
        r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
           <BatchSequence><Batch><Statements>
             <StmtSimple StatementText="{statement}" StatementSubTreeCost="1.5">
               <QueryPlan><RelOp NodeId="0" PhysicalOp="{op}" LogicalOp="{op}" EstimateRows="1000"
                                 EstimatedTotalSubtreeCost="1.5">
                 <Object Database="[example]" Schema="[dbo]" Table="{object}" />
               </RelOp></QueryPlan>
             </StmtSimple>
           </Statements></Batch></BatchSequence></ShowPlanXML>"#
    )
}

/// The `Explain` the app sent: the query it reports under, its script, and whether it asked for the
/// plan of a real run.
fn sent_explain(sent: &Receiver<Command>) -> (u64, String, bool) {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Explain {
                query_id,
                sql,
                actual,
            } => Some((query_id, sql, actual)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the app sent no plan request"))
}

/// What the app sent since the last look.
fn sent_commands(sent: &Receiver<Command>) -> Vec<Command> {
    sent.try_iter().collect()
}

/// Whether the status line says in red that a plan could not be read.
fn plan_failure_shown(app: &mut App) -> bool {
    let color = egui::Visuals::light().error_fg_color;
    colored(|ui| app.show_status(ui))
        .iter()
        .any(|(text, shown)| text.starts_with("the plan is not readable:") && *shown == color)
}

// an actual plan runs its script, so a write in it writes: skipping the gate would let Ctrl+Shift+L
// write to a database that asks to be asked, and answering its question with a run instead of a plan
// request would run the script twice.
#[test]
fn an_actual_plan_goes_through_the_run_gate_and_answers_with_a_plan_request() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    let key = test_key("reporting");
    events.send(Event::ContextChanged(key.clone())).unwrap();
    app.drain_events();
    assert!(
        app.confirm_writes_on(APP_PROFILE),
        "prod asks before it writes"
    );

    app.explain("DELETE FROM t".to_owned(), true);
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the write question is open")
            .dialog
            .kind(),
        ConfirmKind::Write
    );
    assert!(no_run_sent(&sent), "the question sends nothing yet");

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    let (query_id, sql, actual) = sent_explain(&sent);
    assert_eq!(
        query_id,
        link_mut(&mut app).session.query_id,
        "the plan reports under the query that asked for it"
    );
    assert_eq!(sql, "DELETE FROM t", "the plan of the asked script");
    assert!(actual, "the answer asks for the plan of a run");
    assert!(
        store(&app)
            .history(&key, "", 10)
            .expect("history")
            .is_empty(),
        "a plan request is not a query the user ran: it is not logged"
    );
}

// an actual plan the gate allows has to go out at once, and as a plan request: sending the estimate
// instead answers Ctrl+Shift+L with the plan of a run that never happened.
#[test]
fn an_actual_plan_the_gate_allows_goes_out_at_once() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "reporting");
    let key = test_key("reporting");
    events.send(Event::ContextChanged(key.clone())).unwrap();
    app.drain_events();
    assert!(
        !app.confirm_writes_on(APP_PROFILE),
        "dev does not ask before it writes"
    );

    app.explain("DELETE FROM t".to_owned(), true);

    let (query_id, sql, actual) = sent_explain(&sent);
    assert_eq!(
        query_id,
        link_mut(&mut app).session.query_id,
        "a query of its own"
    );
    assert_eq!(sql, "DELETE FROM t");
    assert!(actual, "Ctrl+Shift+L asks for the plan of a run");
    assert!(
        link_mut(&mut app).session.is_running(),
        "the plan request runs"
    );
    assert!(
        store(&app)
            .history(&key, "", 10)
            .expect("history")
            .is_empty(),
        "and is not logged"
    );
}

// an actual plan runs its script, so on a read-only connection it needs the same override question
// as a run — and its answer is a plan request, which carries no write override of its own.
#[test]
fn an_actual_plan_asks_for_the_override_and_answers_with_a_plan_request() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Acceptance, true, "reporting");
    link_mut(&mut app).override_on = true;

    app.explain("DELETE FROM t".to_owned(), true);
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the override question is open")
            .dialog
            .kind(),
        ConfirmKind::Override
    );
    assert!(
        !link_mut(&mut app).override_on,
        "the override is spent by the question it was ticked for"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    let asked = sent_commands(&sent);
    assert!(
        asked.iter().any(|command| matches!(command,
            Command::Explain { sql, actual: true, .. } if sql == "DELETE FROM t")),
        "the answer sends the plan request"
    );
    assert!(
        !asked
            .iter()
            .any(|command| matches!(command, Command::Execute { .. })),
        "a plan request is not a run"
    );
}

// an estimated plan runs nothing, so asking about its writes would block a request that cannot
// write — and would spend the write override of the run it was ticked for.
#[test]
fn an_estimated_plan_asks_nothing_and_spends_no_override() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "reporting");
    link_mut(&mut app).override_on = true;

    app.explain("DELETE FROM t".to_owned(), false);

    assert!(
        app.confirm.is_none(),
        "an estimated plan runs nothing: nothing to confirm"
    );
    let (query_id, sql, actual) = sent_explain(&sent);
    assert_eq!(
        query_id,
        link_mut(&mut app).session.query_id,
        "a query of its own"
    );
    assert_eq!(sql, "DELETE FROM t");
    assert!(!actual, "Ctrl+L asks for the estimate");
    assert!(
        link_mut(&mut app).override_on,
        "the write override waits for the run it was ticked for"
    );
}

// a plan request sent while a query runs leaves the worker streaming two queries at once, and one
// sent with a question open answers a question nobody asked.
#[test]
fn a_plan_request_waits_for_the_connection_to_be_free() {
    let (mut app, sent, events) = app_on_test_channels();
    app.explain("SELECT 1".to_owned(), false);
    assert!(sent.try_recv().is_err(), "not connected: nothing to plan");

    connect_as(&mut app, Environment::Production, false, "reporting");
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    app.run("SELECT 1".to_owned());
    sent_execute(&sent);
    app.explain("SELECT 2".to_owned(), false);
    assert!(
        sent.try_recv().is_err(),
        "a running query is not interrupted by a plan request"
    );

    finish_query(&mut app, &events);
    app.run("DELETE FROM t".to_owned());
    assert!(app.confirm.is_some(), "the write question is open");
    app.explain("DELETE FROM u".to_owned(), true);
    assert!(
        no_run_sent(&sent),
        "an open question is not answered by a plan request"
    );
}

// the worker reports one showplan document per statement: parsing the event as one document, or
// keeping only its first plan, hides the plan of every statement after the first — and a plan that
// arrives without taking the tab leaves the user looking at rows they did not ask for.
#[test]
fn a_plan_event_shows_one_plan_per_statement_and_selects_the_plan_tab() {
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
    events
        .send(Event::Plan {
            query_id,
            xml: vec![
                showplan(
                    "SELECT id FROM dbo.orders",
                    "Clustered Index Scan",
                    "orders",
                ),
                showplan("SELECT * FROM dbo.customers", "Table Scan", "customers"),
            ],
        })
        .unwrap();
    app.drain_events();

    assert_eq!(app.tabs.active().plans.len(), 2, "one plan per statement");
    assert_eq!(
        app.tab,
        ResultsTab::Plan,
        "a plan arriving brings the plan tab forward"
    );

    let ctx = egui::Context::default();
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(names(&drawn, PLAN_TAB), "the plan tab: {drawn:?}");
    assert!(
        names(&drawn, "Result 1 (3 rows)"),
        "it stands next to the result tabs"
    );
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("Clustered Index Scan")),
        "the plan of the first statement is drawn: {drawn:?}"
    );
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("SELECT * FROM dbo.customers")),
        "and the plan of the second statement is drawn: {drawn:?}"
    );

    let at = text_center(&ctx, |ui| app.show_results(ui), "Result 1 (3 rows)");
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
    assert_eq!(app.tab, ResultsTab::Set(0), "the result tab is clickable");
    assert!(names(&drawn, "x"), "and brings its grid back: {drawn:?}");
}

// the plan of a script that returns no rows is the common case of Ctrl+L: an early return on empty
// result sets leaves that plan undrawn.
#[test]
fn a_plan_without_result_sets_still_gets_its_tab() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    app.explain("SELECT id FROM dbo.orders".to_owned(), false);
    let (query_id, _, _) = sent_explain(&sent);
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan(
                "SELECT id FROM dbo.orders",
                "Clustered Index Scan",
                "orders",
            )],
        })
        .unwrap();
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        names(&drawn, PLAN_TAB),
        "the plan tab is there without a result tab: {drawn:?}"
    );
    assert!(
        !drawn.iter().any(|text| text.starts_with("Result ")),
        "and there is no result tab to click: {drawn:?}"
    );
    assert!(
        drawn
            .iter()
            .any(|text| text.contains("Clustered Index Scan")),
        "the plan is drawn: {drawn:?}"
    );
}

// the plans that parsed are the answer the user got: a document the parser refuses may not clear
// them, and may not leave the tab they are on unselected.
#[test]
fn a_refused_showplan_keeps_the_plan_that_parsed() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![
                showplan(
                    "SELECT id FROM dbo.orders",
                    "Clustered Index Scan",
                    "orders",
                ),
                "not a showplan".to_owned(),
            ],
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().plans.len(),
        1,
        "the plan that parsed stays on screen"
    );
    assert_eq!(app.tab, ResultsTab::Plan, "on the tab it belongs to");
    assert!(plan_failure_shown(&mut app), "and the refusal is said");
}

// a showplan the parser refuses must say so where the user reads it: an empty plan tab, or the
// status line staying silent, leaves no answer at all to the question that was asked.
#[test]
fn an_unparsable_plan_says_so_in_the_status() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Plan {
            query_id,
            xml: vec!["not a showplan".to_owned()],
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.active().plans.is_empty(),
        "nothing was parsed, nothing is shown"
    );
    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "and no empty plan tab is opened for it"
    );
    assert!(plan_failure_shown(&mut app), "the status line says why");
}

// the worker keeps answering a query the user replaced: the plan of that query would take the tab
// of the results now on screen, and its failure would be blamed on the query that is running.
#[test]
fn a_plan_of_a_replaced_query_changes_nothing() {
    let (mut app, _sent, events) = app_on_test_channels();
    let first = connected_query(&mut app, "SELECT id FROM dbo.orders");
    finish_query(&mut app, &events);

    connected_query(&mut app, "SELECT id FROM dbo.customers");
    events
        .send(Event::Plan {
            query_id: first,
            xml: vec![showplan(
                "SELECT id FROM dbo.orders",
                "Clustered Index Scan",
                "orders",
            )],
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.active().plans.is_empty(),
        "the late plan is not shown"
    );
    assert_eq!(app.plan_error, None, "and its failure is not blamed");
    assert_eq!(app.tab, ResultsTab::Set(0), "the new query keeps its tabs");
}

// a plan on screen belongs to the query that planned: the next query opening on the plan tab shows
// the plan of a query that is gone, and a plan failure of that query keeps saying so.
#[test]
fn the_next_query_drops_the_plan_on_screen() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![
                showplan(
                    "SELECT id FROM dbo.orders",
                    "Clustered Index Scan",
                    "orders",
                ),
                "not a showplan".to_owned(),
            ],
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        app.tab,
        ResultsTab::Plan,
        "the plan that parsed is on screen"
    );
    assert!(app.plan_error.is_some(), "with the refusal next to it");

    finish_query(&mut app, &events);
    connected_query(&mut app, "SELECT id FROM dbo.customers");
    assert!(
        app.tabs.active().plans.is_empty(),
        "the plan of the query before is gone"
    );
    assert_eq!(app.plan_error, None, "and so is its failure");
    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "the new query starts at its first tab"
    );
}

// with the plans on screen there is no set to take: menus still indexing a set would export rows the
// user is not looking at, and the viewer would show a cell of a hidden grid.
#[test]
fn the_plan_tab_offers_no_export_and_no_cell_viewer() {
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
    app.cell = vec![Some(Selection { row: 0, col: 0 })];
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan(
                "SELECT id FROM dbo.orders",
                "Clustered Index Scan",
                "orders",
            )],
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.tab, ResultsTab::Plan);

    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        !names(
            &drawn,
            &format!("{} {EXPORT} {}", icons::EXPORT, icons::CARET_DOWN)
        ),
        "no export menu over a plan: {drawn:?}"
    );
    assert!(
        !names(
            &drawn,
            &format!("{} {COPY} {}", icons::COPY, icons::CARET_DOWN)
        ),
        "no copy menu over a plan: {drawn:?}"
    );
    assert!(
        texts(|ui| app.show_cell_viewer(ui)).is_empty(),
        "and no cell viewer"
    );
}

// a plan belongs to the tab that asked for it: taking the plan tab forward in the tab on screen
// hides the results the user is looking at, and its refusal is not that tab's to report.
#[test]
fn a_plan_of_another_tab_leaves_the_results_on_screen() {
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
    app.tabs.add();

    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan(
                "SELECT id FROM dbo.orders",
                "Clustered Index Scan",
                "orders",
            )],
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.active().plans.is_empty(),
        "the plan is not the tab on screen's"
    );
    let drawn = texts(|ui| app.show_results(ui));
    assert!(!names(&drawn, PLAN_TAB), "no plan tab here: {drawn:?}");

    app.tabs.select(0);
    assert_eq!(app.tabs.active().plans.len(), 1, "it waits in its own tab");
}

/// A path in the temp dir that no other test of this run uses.
fn plan_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("osprey-plan-{}-{name}", std::process::id()))
}

// a saved plan is the document the server sent: a writer that went through the parsed tree would
// drop the whitespace, the attributes the tree does not model, and the bytes the DBA's tools diff.
#[test]
fn a_saved_plan_is_the_xml_as_received() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    let document = format!(
        "{}\n<!-- kept -->\n",
        showplan("SELECT id FROM dbo.orders", "Table Scan", "orders")
    );
    events
        .send(Event::Plan {
            query_id,
            xml: vec![document.clone()],
        })
        .unwrap();
    app.drain_events();
    let path = plan_path("saved.sqlplan");

    assert!(app.plan_is_savable());
    app.save_plan_to(&path);

    let saved = std::fs::read(&path).expect("the saved file");
    std::fs::remove_file(&path).ok();
    assert_eq!(saved, document.as_bytes());
}

// SSMS writes UTF-16 with a byte order mark; reading it as UTF-8 would refuse every file a DBA mails.
#[test]
fn a_utf16_plan_file_opens_without_a_connection_and_saves_back_as_it_was() {
    let (mut app, sent, _events) = app_on_test_channels();
    let document = showplan("SELECT id FROM dbo.orders", "Table Scan", "orders");
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(document.encode_utf16().flat_map(u16::to_le_bytes));
    let path = plan_path("mailed.sqlplan");
    std::fs::write(&path, &bytes).expect("the plan file");

    app.open_plan_file(&path);
    std::fs::remove_file(&path).ok();

    assert_eq!(app.tab, ResultsTab::Plan);
    assert_eq!(app.tabs.active().plans.len(), 1);
    assert_eq!(
        app.tabs.active().title,
        path.file_name().unwrap().to_string_lossy()
    );
    assert!(sent_commands(&sent).is_empty(), "opening asks no server");
    let copy = plan_path("copy.sqlplan");
    app.save_plan_to(&copy);
    let saved = std::fs::read(&copy).expect("the saved file");
    std::fs::remove_file(&copy).ok();
    assert_eq!(saved, bytes);
}

// a file that is not a plan must say so and leave the tabs as they were; a panic or an empty plan
// tab would lose the user's work or hide the reason.
#[test]
fn a_malformed_plan_file_shows_a_message_and_opens_no_tab() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let tabs_before = app.tabs.saved().len();
    let path = plan_path("broken.sqlplan");
    std::fs::write(&path, "<ShowPlanXML><BatchSequence>").expect("the plan file");

    app.open_plan_file(&path);
    std::fs::remove_file(&path).ok();

    assert_eq!(app.tabs.saved().len(), tabs_before);
    assert!(app.tabs.active().plans.is_empty());
    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "the results area stays where it was"
    );
    let message = app.plan_error.clone().expect("a message");
    assert!(message.contains("broken.sqlplan"), "{message}");

    for (name, bytes) in [
        ("not-a-plan.sqlplan", b"<root/>".to_vec()),
        ("binary.sqlplan", vec![0x00, 0x9F, 0xFF, 0xFE, 0x41]),
        ("odd.sqlplan", vec![0xFF, 0xFE, b'<', 0x00, b'a']),
    ] {
        let path = plan_path(name);
        std::fs::write(&path, bytes).expect("the plan file");
        app.plan_error = None;
        app.open_plan_file(&path);
        std::fs::remove_file(&path).ok();
        assert!(app.plan_error.is_some(), "{name} says why it is no plan");
        assert_eq!(app.tabs.saved().len(), tabs_before, "{name} opens no tab");
    }

    let missing = plan_path("missing.sqlplan");
    app.open_plan_file(&missing);
    // The app's own words are what is held: the OS words a missing file its own way per platform
    // ("No such file or directory" on Linux, "The system cannot find the file specified" on
    // Windows), and both arrive behind the same colon.
    assert!(
        app.plan_error.as_deref().is_some_and(
            |text| text.contains("missing.sqlplan") && text.contains("is not a readable plan")
        ),
        "a file that cannot be read says so too: {:?}",
        app.plan_error
    );
}

/// A plan file `name` holding `document` in `encoding`, and its path.
fn plan_file(name: &str, document: &str, encoding: &str) -> std::path::PathBuf {
    let bytes: Vec<u8> = match encoding {
        "utf8-bom" => [&[0xEF, 0xBB, 0xBF][..], document.as_bytes()].concat(),
        "utf16-be" => [0xFE, 0xFF]
            .into_iter()
            .chain(document.encode_utf16().flat_map(u16::to_be_bytes))
            .collect(),
        _ => document.as_bytes().to_vec(),
    };
    let path = plan_path(name);
    std::fs::write(&path, bytes).expect("the plan file");
    path
}

// a byte order mark that stays in the text, or an endianness read the wrong way round, makes the
// parser refuse a file a DBA mailed; and an opened file must add a tab, not replace the one in use.
#[test]
fn plan_files_in_every_encoding_open_in_a_tab_of_their_own() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let document = showplan("SELECT id FROM dbo.orders", "Table Scan", "orders");
    app.plan_error = Some("an earlier failure".to_owned());
    app.tabs.active().editor.text = "SELECT 1".to_owned();
    let first = app.tabs.active().id;

    for (index, encoding) in ["utf8-bom", "utf16-be", "utf8"].into_iter().enumerate() {
        let path = plan_file(&format!("{encoding}.sqlplan"), &document, encoding);
        app.open_plan_file(&path);
        std::fs::remove_file(&path).ok();
        assert_eq!(app.tabs.saved().len(), index + 2, "{encoding}");
        assert_eq!(app.tabs.active().plans.len(), 1, "{encoding}");
        assert_eq!(app.plan_error, None, "{encoding}");
    }
    app.tabs.select(0);
    assert_eq!(app.tabs.active().id, first);
    assert_eq!(app.tabs.active().editor.text, "SELECT 1");
}

// the offsets of a save: the second document written over the first loses a plan, and a first one
// renamed breaks the name the user chose.
#[test]
fn several_documents_save_beside_each_other_as_received() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1; SELECT 2; SELECT 3");
    let documents: Vec<String> = ["a", "b", "c"]
        .iter()
        .map(|object| showplan("SELECT 1", "Table Scan", object))
        .collect();
    events
        .send(Event::Plan {
            query_id,
            xml: documents.clone(),
        })
        .unwrap();
    app.drain_events();
    let path = plan_path("batch.sqlplan");

    app.save_plan_to(&path);

    for (name, document) in [
        ("batch.sqlplan", &documents[0]),
        ("batch-2.sqlplan", &documents[1]),
        ("batch-3.sqlplan", &documents[2]),
    ] {
        let file = plan_path(name);
        let saved = std::fs::read(&file).expect(name);
        std::fs::remove_file(&file).ok();
        assert_eq!(saved, document.as_bytes(), "{name}");
    }
    assert_eq!(app.plan_error, None);
}

// a save that fails must say so (the user thinks the plan is on disk), and a later good save clears
// the message.
#[test]
fn a_save_that_fails_says_why_and_a_good_save_clears_it() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan("SELECT 1", "Table Scan", "orders")],
        })
        .unwrap();
    app.drain_events();

    app.save_plan_to(&plan_path("no-such-dir").join("plan.sqlplan"));
    assert!(
        app.plan_error
            .as_deref()
            .is_some_and(|text| text.starts_with("saving the plan to")),
        "{:?}",
        app.plan_error
    );

    let path = plan_path("fine.sqlplan");
    app.save_plan_to(&path);
    std::fs::remove_file(&path).ok();
    assert_eq!(app.plan_error, None);
}

// Save is offered from this predicate: a tab without a plan, or one whose plan a later run cleared,
// must not offer a file of the plan before.
#[test]
fn only_a_tab_that_holds_a_plan_can_save_one() {
    let (mut app, _sent, events) = app_on_test_channels();
    assert!(!app.plan_is_savable(), "a new tab has no plan");
    let query_id = connected_query(&mut app, "SELECT 1");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan("SELECT 1", "Table Scan", "orders")],
        })
        .unwrap();
    app.drain_events();
    assert!(app.plan_is_savable());

    app.tabs.active().plans.clear();
    assert!(!app.plan_is_savable(), "its plan is gone");
}

// a closed tab keeps no XML: a session that opens and closes plans would hold every one of them.
#[test]
fn closing_a_tab_drops_the_plan_documents_it_held() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let document = showplan("SELECT 1", "Table Scan", "orders");
    let path = plan_file("closing.sqlplan", &document, "utf8");
    app.open_plan_file(&path);
    std::fs::remove_file(&path).ok();
    assert_eq!(app.plan_files.documents.len(), 1);

    app.tabs.close_active();
    app.forget_closed_plans();

    assert!(app.plan_files.documents.is_empty());
}

/// A file dropped on the window.
#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

// the drop is half of the card: an upper-case extension is a plan, another file is not one, and
// every plan dropped together gets its own tab.
#[test]
fn dropped_plan_files_open_and_other_files_are_left_alone() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let document = showplan("SELECT 1", "Table Scan", "orders");
    let upper = plan_file("UPPER.SQLPLAN", &document, "utf8");
    let lower = plan_file("lower.sqlplan", &document, "utf8");
    let other = plan_file("notes.txt", &document, "utf8");
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        dropped_files: [&upper, &lower, &other]
            .into_iter()
            .map(|path| std::sync::Arc::new(Dropped(path.clone())) as egui::DroppedFileHandle)
            .collect(),
        ..Default::default()
    };

    ctx.run_ui(input, |ui| app.open_dropped_plans(ui.ctx()))
        .drop_without_applying_deltas();

    for path in [&upper, &lower, &other] {
        std::fs::remove_file(path).ok();
    }
    assert_eq!(app.tabs.saved().len(), 3, "the first tab and one per plan");
    assert_eq!(app.plan_error, None);
}

fn chosen_plan() -> Option<std::path::PathBuf> {
    Some(plan_path("dialog.sqlplan"))
}

fn closed_dialog() -> Option<std::path::PathBuf> {
    None
}

fn saved_name(name: &str) -> Option<std::path::PathBuf> {
    assert_eq!(name, "plan.sqlplan");
    Some(plan_path("dialog-saved.sqlplan"))
}

// the dialogs decide whether anything happens: closing one must neither open a tab nor write a
// file, and a chosen path must be the one that is read and written.
#[test]
fn the_dialogs_open_and_save_only_when_a_file_is_chosen() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan("SELECT 1", "Table Scan", "orders")],
        })
        .unwrap();
    app.drain_events();
    let saved = plan_path("dialog-saved.sqlplan");
    app.plan_files.dialog.open_file = closed_dialog;
    app.plan_files.dialog.save_file = |_| None;
    let tabs = app.tabs.saved().len();

    app.open_plan_dialog();
    app.save_plan_dialog();
    assert_eq!(app.tabs.saved().len(), tabs);
    assert!(!saved.exists());

    app.plan_files.dialog.save_file = saved_name;
    app.save_plan_dialog();
    let written = std::fs::read(&saved).expect("the saved file");
    std::fs::write(plan_path("dialog.sqlplan"), &written).expect("the plan file");
    std::fs::remove_file(&saved).ok();
    app.plan_files.dialog.open_file = chosen_plan;
    app.open_plan_dialog();
    std::fs::remove_file(plan_path("dialog.sqlplan")).ok();
    assert_eq!(app.tabs.saved().len(), tabs + 1);
    assert_eq!(app.tab, ResultsTab::Plan);
}

fn compared_file() -> Option<std::path::PathBuf> {
    Some(plan_path("compared.sqlplan"))
}

// the plan of a run must compare with a file that was never connected to anything: a compare that
// needs the file in a tab, or reads it as a second live plan, cannot answer "why did my query change".
#[test]
fn a_live_plan_compares_with_a_file_and_marks_what_differs() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan(
                "SELECT id FROM dbo.orders",
                "Table Scan",
                "orders",
            )],
        })
        .unwrap();
    app.drain_events();
    app.plan_files.dialog.open_file = compared_file;
    let path = plan_path("compared.sqlplan");

    std::fs::write(
        &path,
        showplan("SELECT id FROM dbo.orders", "Table Scan", "orders"),
    )
    .expect("the plan file");
    app.compare_with_file();
    let same = texts(|ui| app.show_results(ui));

    std::fs::write(
        &path,
        showplan("SELECT id FROM dbo.orders", "Index Seek", "orders"),
    )
    .expect("the plan file");
    app.compare_with_file();
    let changed = texts(|ui| app.show_results(ui));
    std::fs::remove_file(&path).ok();

    assert!(names(&same, NO_DIFFERENCES), "{same:?}");
    assert!(!names(&same, DIFFERS), "{same:?}");
    assert!(!names(&changed, NO_DIFFERENCES), "{changed:?}");
    assert!(names(&changed, DIFFERS), "{changed:?}");
    assert!(changed.iter().any(|text| text.contains("Index Seek")));
    assert_eq!(app.plan_error, None);
}

/// A connected app whose first tab holds the live plan of `Table Scan` over `orders`, shown on the
/// Plan tab.
fn app_with_live_plan() -> (App, Sender<Event>) {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![showplan(
                "SELECT id FROM dbo.orders",
                "Table Scan",
                "orders",
            )],
        })
        .unwrap();
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: std::time::Duration::ZERO,
            total_rows: 0,
        })
        .unwrap();
    app.drain_events();
    (app, events)
}

/// Writes a plan file of `Index Seek` over `orders` under `name` and returns its path.
fn seek_file(name: &str) -> std::path::PathBuf {
    let path = plan_path(name);
    std::fs::write(
        &path,
        showplan("SELECT id FROM dbo.orders", "Index Seek", "orders"),
    )
    .expect("the plan file");
    path
}

// the other half of "tabs or files": a plan opened in another tab must be the right-hand side, and
// a document of that tab that no longer reads must not take the readable ones down with it.
#[test]
fn a_live_plan_compares_with_the_plans_of_another_tab() {
    let (mut app, _events) = app_with_live_plan();
    let live = app.tabs.active().id;
    let path = seek_file("other-tab.sqlplan");
    app.open_plan_file(&path);
    std::fs::remove_file(&path).ok();
    let other = app.tabs.active().id;
    let seek = app.plan_files.documents[&other][0].clone();
    app.plan_files.keep(other, vec![b"not xml".to_vec(), seek]);

    app.tabs.select(0);
    app.show_tab_results();
    app.tab = ResultsTab::Plan;
    assert_eq!(app.tabs.active().id, live);
    app.compare_with_tab(other, "other".to_owned());
    let drawn = texts(|ui| app.show_results(ui));

    assert!(names(&drawn, DIFFERS), "{drawn:?}");
    assert!(drawn.iter().any(|text| text.contains("Index Seek")));
    assert!(drawn.iter().any(|text| text.contains("Table Scan")));
}

// a file that is no plan must not replace or clear the comparison on screen: the user would lose
// the answer they were reading and get no reason
#[test]
fn an_unreadable_file_leaves_the_open_comparison_and_says_why() {
    let (mut app, _events) = app_with_live_plan();
    let path = seek_file("kept.sqlplan");
    app.compare_with_path(&path);
    std::fs::write(&path, "not xml").expect("the file");

    app.compare_with_path(&path);
    std::fs::remove_file(&path).ok();

    let compare = app.plan_compare.as_ref().expect("the comparison stays");
    assert_eq!(
        compare.right.0,
        "osprey-plan-".to_owned() + &format!("{}-kept.sqlplan", std::process::id())
    );
    assert!(app.plan_error.is_some());
}

// zip would drop statements without a word; the user must be told that part was not compared
#[test]
fn statements_one_side_lacks_are_announced_not_dropped() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1; SELECT 2");
    events
        .send(Event::Plan {
            query_id,
            xml: vec![
                showplan("SELECT 1", "Table Scan", "orders"),
                showplan("SELECT 2", "Table Scan", "orders"),
            ],
        })
        .unwrap();
    app.drain_events();
    let path = seek_file("fewer.sqlplan");
    app.compare_with_path(&path);
    std::fs::remove_file(&path).ok();

    let drawn = texts(|ui| app.show_results(ui));

    assert!(
        drawn
            .iter()
            .any(|text| text == "2 statements against 1: only the first 1 are compared"),
        "{drawn:?}"
    );
}

// a comparison left over from another tab or an earlier run would sit on top of the plan the user
// is now looking at
#[test]
fn a_comparison_ends_when_another_tab_or_a_new_run_takes_over() {
    let (mut app, _events) = app_with_live_plan();
    let path = seek_file("stale.sqlplan");
    app.compare_with_path(&path);
    std::fs::remove_file(&path).ok();
    assert!(app.plan_compare.is_some());

    app.tabs.add();
    app.show_tab_results();
    assert!(app.plan_compare.is_none(), "another tab");

    app.tabs.select(0);
    app.show_tab_results();
    app.tab = ResultsTab::Plan;
    let path = seek_file("stale2.sqlplan");
    app.compare_with_path(&path);
    std::fs::remove_file(&path).ok();
    assert!(app.plan_compare.is_some());
    app.run("SELECT 2".to_owned());
    assert!(app.plan_compare.is_none(), "a new run");
}

// closing the comparison must bring back the plain plan, or the user is stuck in the compare view
#[test]
fn closing_the_comparison_shows_the_plan_again() {
    let (mut app, _events) = app_with_live_plan();
    let path = seek_file("closed.sqlplan");
    app.compare_with_path(&path);
    std::fs::remove_file(&path).ok();

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let close = text_center(&ctx, |ui| app.show_results(ui), CLOSE_COMPARE);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(close));

    assert!(app.plan_compare.is_none());
    let drawn = texts(|ui| app.show_results(ui));
    assert!(!names(&drawn, CLOSE_COMPARE), "{drawn:?}");
}
