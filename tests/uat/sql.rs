//! Scenarios on the SQL Server demo data (`demo_shop`, loaded by `examples/seed_fixtures.rs`).

use std::time::Duration;

use mssql_ui::store::profiles::{Environment, Kind, Profile};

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
    uat.shot("connected");

    uat.click("demo_shop");
    uat.wait_for("sales", ANSWER);
    uat.shot("database-open");

    uat.click("sales");
    uat.wait_for("Tables", ANSWER);
    uat.click("Tables");
    uat.wait_for("orders", ANSWER);
    uat.shot("schema-open");

    uat.click("orders");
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
