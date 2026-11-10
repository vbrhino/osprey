use super::*;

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

/// The `Explain` the app sent: its script and whether it asked for the plan of a real run.
fn sent_explain(sent: &Receiver<Command>) -> (String, bool) {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Explain { sql, actual, .. } => Some((sql, actual)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the app sent no plan request"))
}

// an actual plan runs its script, so a write in it writes: skipping the gate would let Ctrl+Shift+L
// write to a database that asks to be asked, and answering its question with a run instead of a
// plan request would run the script twice.
#[test]
fn an_actual_plan_goes_through_the_run_gate_and_answers_with_a_plan_request() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    let key = test_key("reporting");
    events.send(Event::ContextChanged(key.clone())).unwrap();
    app.drain_events();
    assert!(app.confirm_writes_on(), "prod asks before it writes");

    app.explain("DELETE FROM t".to_owned(), true);
    assert!(
        app.confirm.is_some(),
        "an actual plan runs the script: it is asked about first"
    );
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

    let (sql, actual) = sent_explain(&sent);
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

// an estimated plan runs nothing, so asking about its writes would block a request that cannot
// write — and would spend the write override of the run it was ticked for.
#[test]
fn an_estimated_plan_asks_nothing_and_spends_no_override() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "reporting");
    app.override_on = true;

    app.explain("DELETE FROM t".to_owned(), false);

    assert!(
        app.confirm.is_none(),
        "an estimated plan runs nothing: nothing to confirm"
    );
    let (sql, actual) = sent_explain(&sent);
    assert_eq!(sql, "DELETE FROM t");
    assert!(!actual, "Ctrl+L asks for the estimate");
    assert!(
        app.override_on,
        "the write override waits for the run it was ticked for"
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

    assert_eq!(app.plans.len(), 2, "one plan per statement");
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

    assert!(app.plans.is_empty(), "nothing was parsed, nothing is shown");
    let color = egui::Visuals::light().error_fg_color;
    assert!(
        colored(|ui| app.show_status(ui))
            .iter()
            .any(|(text, shown)| text.starts_with("the plan is not readable:") && *shown == color),
        "the status line says why: {:?}",
        app.plan_error
    );
}

// the worker keeps answering a query the user replaced: the plan of that query would take the tab
// of the results now on screen, and its parse failure would blame the query that is running.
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

    assert!(app.plans.is_empty(), "the late plan is not shown");
    assert_eq!(app.plan_error, None, "and its failure is not blamed");
    assert_eq!(app.tab, ResultsTab::Set(0), "the new query keeps its tabs");
}
