//! Scenarios on the SQL Server demo data (`demo_shop`, loaded by `examples/seed_fixtures.rs`).

use std::time::Duration;

use osprey::store::profiles::{Environment, Kind, Profile};

use crate::support::{Uat, mssql_server};

/// How long a scenario waits for the server to answer one step.
const ANSWER: Duration = Duration::from_secs(15);

/// A SQL Server profile named `name` on the test server, opening `demo_shop`.
fn demo_profile(name: &str, environment: Environment, read_only: bool) -> Option<Profile> {
    let mut cfg = mssql_server()?;
    cfg.database = Some("demo_shop".to_owned());
    cfg.read_only = read_only;
    Some(Profile {
        id: None,
        folder: String::new(),
        name: name.to_owned(),
        environment,
        ai_local_only: false,
        cfg,
        kind: Kind::Mssql,
        color: None,
    })
}

/// Opens `demo_shop` down to its `orders` table and waits for the tab that table runs in.
/// The grouped view lists the tables of a schema directly under it, and every row is labelled with
/// its kind glyph, so the scenario reaches them by name through `click_row`.
fn open_orders(uat: &mut Uat) {
    uat.click_row("demo_shop");
    uat.wait_for("sales", ANSWER);
    uat.click_row("sales");
    uat.wait_for("orders", ANSWER);
    uat.click_row("orders");
    uat.wait_for("1000 rows in", ANSWER);
    uat.wait_for_health(ANSWER);
}

#[test]
#[ignore]
fn browsing_a_table_shows_its_first_thousand_rows() {
    let Some(profile) = demo_profile("Demo tst", Environment::Test, false) else {
        return;
    };
    let mut uat = Uat::start("browsing_a_table_shows_its_first_thousand_rows", &[profile]);
    uat.shot("profile-listed");

    uat.click("Demo tst");
    uat.wait_for("Disconnect", ANSWER);
    uat.wait_for("demo_shop", ANSWER);
    uat.wait_for_health(ANSWER);
    uat.shot("connected");

    uat.click_row("demo_shop");
    uat.wait_for("sales", ANSWER);
    uat.shot("database-open");

    uat.click_row("sales");
    uat.wait_for("orders", ANSWER);
    uat.shot("schema-open");

    uat.click_row("orders");
    uat.wait_for("1000 rows in", ANSWER);
    assert!(uat.sees_exactly("status"), "the grid has a status column");
    assert!(
        ["open", "paid", "shipped", "cancelled"]
            .iter()
            .any(|state| uat.sees_exactly(state)),
        "a cell of the status column is visible"
    );
    uat.shot("orders-browsed");
}

#[test]
#[ignore]
fn a_read_only_production_profile_refuses_a_delete() {
    let Some(profile) = demo_profile("Demo prod", Environment::Production, true) else {
        return;
    };
    let mut uat = Uat::start(
        "a_read_only_production_profile_refuses_a_delete",
        &[profile],
    );
    uat.shot("profile-listed");

    uat.right_click("Demo prod");
    uat.click("New query");
    uat.wait_for("Disconnect", ANSWER);
    uat.wait_for_health(ANSWER);
    uat.shot("connected");

    uat.click_editor();
    uat.type_text("DELETE FROM sales.orders WHERE id = 1");
    uat.key(egui::Key::Escape);
    uat.shot("delete-typed");

    uat.click("Run");
    uat.wait_for("read-only connection: DELETE is not allowed", ANSWER);
    uat.shot("delete-refused");

    uat.click("New tab");
    uat.click_editor();
    uat.type_text("SELECT COUNT(*) AS n FROM sales.orders WHERE id = 1");
    uat.key(egui::Key::Escape);
    uat.click("Run");
    uat.wait_for("1 rows in", ANSWER);
    assert!(uat.sees_exactly("n"), "the count has its column");
    // The grid numbers its rows from 1, so a count of 0 would show "0" next to that "1".
    assert!(
        uat.sees_exactly("1") && !uat.sees_exactly("0"),
        "order 1 is still there"
    );
    uat.shot("order-still-there");
}

// a header's `Filter on column` has to reach the server, not just the screen: a filter applied to
// the rows already on screen would keep showing a thousand rows for a customer that has twenty-five.
#[test]
#[ignore]
fn filtering_orders_of_one_customer() {
    let Some(profile) = demo_profile("Demo tst", Environment::Test, false) else {
        return;
    };
    let mut uat = Uat::start("filtering_orders_of_one_customer", &[profile]);
    uat.click("Demo tst");
    uat.wait_for("Disconnect", ANSWER);
    open_orders(&mut uat);
    uat.shot("orders-open");

    uat.right_click("customer_id");
    uat.click("Filter on column");
    uat.type_text("42");
    uat.key(egui::Key::Enter);
    uat.wait_for("25 rows in", ANSWER);
    uat.shot("filtered-on-customer-42");
    assert!(
        uat.editor_text().contains("WHERE [customer_id] = 42"),
        "an int column is compared to a number, not to N'42': the editor holds `{}`",
        uat.editor_text()
    );
}

// the second click on a header has to turn the tab's query around: a header that only ever sorts
// ascending leaves the newest order of the demo data off the top of the grid.
#[test]
#[ignore]
fn sorting_orders_newest_first() {
    let Some(profile) = demo_profile("Demo tst", Environment::Test, false) else {
        return;
    };
    let mut uat = Uat::start("sorting_orders_newest_first", &[profile]);
    uat.click("Demo tst");
    uat.wait_for("Disconnect", ANSWER);
    open_orders(&mut uat);

    uat.click("ordered_at");
    uat.wait_for_editor("ORDER BY [ordered_at];", ANSWER);
    uat.shot("sorted-oldest-first");

    uat.click_containing("ordered_at");
    uat.wait_for_editor("ORDER BY [ordered_at] DESC;", ANSWER);
    uat.wait_for("2026-11-09 23:47", ANSWER);
    let first = uat.first_text_starting_with("2026-").unwrap_or_default();
    assert!(
        first.starts_with("2026-11-09"),
        "the newest order is the first row on screen: {first}"
    );
    uat.shot("sorted-newest-first");
}

// Explain on a writable production profile must not run the script behind the plan: a script that
// switches SHOWPLAN off would execute its later batches for real.
#[test]
#[ignore]
fn a_writable_production_profile_refuses_an_estimated_plan_that_changes_showplan() {
    let Some(profile) = demo_profile("Demo prod", Environment::Production, false) else {
        return;
    };
    let mut uat = Uat::start(
        "a_writable_production_profile_refuses_an_estimated_plan_that_changes_showplan",
        &[profile],
    );

    uat.right_click("Demo prod");
    uat.click("New query");
    uat.wait_for("Disconnect", ANSWER);
    uat.wait_for_health(ANSWER);

    uat.click_editor();
    uat.type_text("SET SHOWPLAN_XML OFF\nGO\nSELECT @@SPID AS spid");
    uat.key(egui::Key::Escape);

    uat.click("Explain");
    uat.wait_for("an estimated plan may not change", ANSWER);
    uat.shot("explain-refused");
}

// a tab runs on the connection it was made for: a bar that followed the last profile clicked in
// the tree instead of the tab on screen would let a query run against the server the user is not
// looking at.
// the pill in the bar opens the list of figures the server reported; a login without a permission
// shows `n/a` for that figure but the item is still listed.
#[test]
#[ignore]
fn the_health_pill_lists_the_figures_of_the_server() {
    let Some(profile) = demo_profile("Demo tst", Environment::Test, false) else {
        return;
    };
    let mut uat = Uat::start(
        "the_health_pill_lists_the_figures_of_the_server",
        &[profile],
    );

    uat.click("Demo tst");
    uat.wait_for("Disconnect", ANSWER);
    uat.wait_for_health(ANSWER);
    uat.click_containing("Server health");
    uat.wait_for("Log", ANSWER);
    assert!(uat.sees_exactly("Log"), "the list has an item Log");
    uat.shot("health-popup");
}

#[test]
#[ignore]
fn two_connections_side_by_side() {
    let (Some(tst), Some(prod)) = (
        demo_profile("Demo tst", Environment::Test, false),
        demo_profile("Demo prod", Environment::Production, true),
    ) else {
        return;
    };
    let mut uat = Uat::start("two_connections_side_by_side", &[tst, prod]);
    uat.shot("two-profiles");

    uat.click("Demo tst");
    uat.wait_for("Disconnect", ANSWER);
    let bar = uat.bar_texts();
    assert!(
        bar.iter().any(|shown| shown == "Demo tst"),
        "the bar names tst: {bar:?}"
    );
    uat.wait_for_health(ANSWER);
    uat.shot("tst-tab");

    uat.click("Demo prod");
    uat.wait_for("Disconnect", ANSWER);
    let bar = uat.bar_texts();
    assert!(
        bar.iter().any(|shown| shown == "Demo prod"),
        "the bar names prod: {bar:?}"
    );
    assert!(
        bar.iter().any(|shown| shown == "READ ONLY"),
        "prod is read-only: {bar:?}"
    );
    uat.shot("prod-tab");

    // the bar lists the tabs of the shown folder and environment: the pill of Test shows the tab
    // last shown there, which is the tst tab.
    uat.click_tab_pill("tst");
    uat.click("Query 1");
    let bar = uat.bar_texts();
    assert!(
        bar.iter().any(|shown| shown == "Demo tst"),
        "the tst tab shows the tst connection: {bar:?}"
    );
    assert!(
        !bar.iter().any(|shown| shown == "READ ONLY"),
        "tst can write: {bar:?}"
    );
    uat.shot("back-to-tst-tab");

    uat.click_tab_pill("prod");
    uat.click("Query 2");
    let bar = uat.bar_texts();
    assert!(
        bar.iter().any(|shown| shown == "Demo prod"),
        "the prod tab shows the prod connection: {bar:?}"
    );
    assert!(
        bar.iter().any(|shown| shown == "READ ONLY"),
        "prod is read-only: {bar:?}"
    );
    uat.shot("back-to-prod-tab");
}

// a long query in History has to end in … before its run count and age: a preview that takes the
// whole row runs into the labels on its right.
#[test]
#[ignore]
fn a_long_history_row_ends_before_its_labels() {
    let Some(profile) = demo_profile("Demo tst", Environment::Test, false) else {
        return;
    };
    let mut uat = Uat::start("a_long_history_row_ends_before_its_labels", &[profile]);
    uat.right_click("Demo tst");
    uat.click("New query");
    uat.wait_for("Disconnect", ANSWER);
    uat.wait_for_health(ANSWER);

    uat.click_editor();
    uat.type_text(&format!("SELECT {} 1 AS one", "1 AS one, ".repeat(30)));
    uat.click("Run");
    uat.wait_for("1 rows in", ANSWER);
    uat.click("History");
    uat.wait_for("1×", ANSWER);
    uat.shot("long-history-row");
}
