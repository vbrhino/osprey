//! Scenarios on the Elasticsearch demo data (`shop-customers`, `shop-orders-2026`, alias
//! `shop-orders`, loaded by `examples/seed_fixtures.rs`).

use std::time::Duration;

use mssql_ui::conn::config::ConnConfig;
use mssql_ui::store::profiles::{Environment, Kind, Profile};
use mssql_ui::ui::icons;

use crate::support::Uat;

/// How long a scenario waits for the cluster to answer one step.
const ANSWER: Duration = Duration::from_secs(15);

/// A read-only Elasticsearch profile named `Search` on the test cluster named by `ES_TEST_*`; None
/// when `ES_TEST_PORT` is unset. Panics on port 9200 (not a scratch cluster).
fn search_profile() -> Option<Profile> {
    let port: u16 = std::env::var("ES_TEST_PORT").ok()?.parse().ok()?;
    assert_ne!(
        port, 9200,
        "port 9200 is not a scratch cluster: UAT refuses it"
    );
    Some(Profile {
        id: None,
        folder: String::new(),
        name: "Search".to_owned(),
        environment: Environment::Production,
        ai_local_only: false,
        cfg: ConnConfig {
            host: std::env::var("ES_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
            port,
            user: "elastic".to_owned(),
            encrypt: false,
            read_only: true,
            ..ConnConfig::default()
        },
        kind: Kind::Elastic,
        color: None,
    })
}

// an index is browsed by clicking it, as a table is: the click has to open its hits as rows, and a
// read-only cluster has to refuse a delete typed into the same tab.
#[test]
#[ignore]
fn an_index_opens_as_hits_and_a_delete_is_refused() {
    let Some(profile) = search_profile() else {
        return;
    };
    let mut uat = Uat::start("an_index_opens_as_hits_and_a_delete_is_refused", &[profile]);
    uat.shot("profile-listed");
    uat.click("Search");
    uat.wait_for("Elasticsearch", ANSWER);
    uat.wait_for("shop-orders-", ANSWER);
    uat.shot("index-tree");

    uat.click(&format!("{} shop-orders-2026", icons::TABLE));
    uat.wait_for("1000 rows in", ANSWER);
    assert!(uat.sees_exactly("_id"), "hits open with their id column");
    assert!(
        uat.sees_exactly("customer_id"),
        "a _source field is a column"
    );
    uat.shot("hits");

    uat.click("New tab");
    uat.click_editor();
    uat.type_text("DELETE /shop-orders-2026");
    uat.key(egui::Key::Escape);
    uat.click("Run");
    uat.wait_for("read-only connection", ANSWER);
    uat.shot("delete-refused");
}
