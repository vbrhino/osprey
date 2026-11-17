//! Scenarios on the Elasticsearch demo data (`shop-customers`, `shop-orders-2026`, alias
//! `shop-orders`, loaded by `examples/seed_fixtures.rs`).

use std::time::Duration;

use osprey::conn::config::ConnConfig;
use osprey::store::profiles::{Environment, Kind, Profile};
use osprey::ui::console_strip::CONSOLE;
use osprey::ui::icons;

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
    uat.wait_for_health(ANSWER);
    uat.shot("index-tree");

    uat.click(&format!("{} shop-orders-2026", icons::TABLE));
    uat.wait_for("1000 rows in", ANSWER);
    assert!(
        uat.sees("GET /shop-orders-2026/_search"),
        "the request is folded to one strip"
    );
    assert!(uat.editor_text().is_empty(), "no editor above the grid");
    assert!(
        uat.sees_exactly("customer_id"),
        "a _source field is a column"
    );
    assert!(
        ["0 lines", "1 line", "2 lines", "3 lines"]
            .iter()
            .any(|shown| uat.sees(shown)),
        "a nested array shows what it holds, not its JSON"
    );
    for silent in ["_index", "_score"] {
        assert!(
            !uat.sees_exactly(silent),
            "{silent} says nothing over one index"
        );
    }
    // the document pane takes the right of the results area: the id column that closes a hits row is
    // reached by scrolling the grid, as a user reaches it
    uat.scroll_until("_id", "customer_id", true);
    assert!(uat.sees_exactly("_id"), "hits open with their id column");
    uat.shot("hits");

    uat.click("New tab");
    uat.click_editor();
    uat.type_text("DELETE /shop-orders-2026");
    uat.key(egui::Key::Escape);
    uat.click("Run");
    uat.wait_for("read-only connection", ANSWER);
    uat.shot("delete-refused");
}

// a user who writes no DSL finds documents by clicking: the chips and the search box have to reach
// the cluster as a request, or the grid keeps showing the first 1000 hits of everything.
#[test]
#[ignore]
fn finding_paid_orders_of_one_customer_without_a_query() {
    let Some(profile) = search_profile() else {
        return;
    };
    let mut uat = Uat::start(
        "finding_paid_orders_of_one_customer_without_a_query",
        &[profile],
    );
    uat.click("Search");
    uat.wait_for("shop-orders-", ANSWER);
    uat.click(&format!("{} shop-orders-2026", icons::TABLE));
    uat.wait_for("1000 rows in", ANSWER);

    uat.scroll_until("status", "created", true);
    uat.right_click("status");
    uat.click("Filter on column");
    uat.type_text("paid");
    uat.scroll_until("customer_id", "lines", false);
    uat.right_click("customer_id");
    uat.click("Filter on column");
    uat.type_text("42");
    uat.shot("chips");
    uat.click("Apply");
    uat.wait_for("GET /shop-orders-2026/_search", ANSWER);
    uat.click(CONSOLE);
    uat.wait_for_editor("\"customer_id\": 42", ANSWER);
    uat.wait_for(" rows in", ANSWER);
    assert!(!uat.sees("1000 rows in"), "the hits are narrowed");
    assert!(!uat.sees("(0 rows)"), "customer 42 has paid orders");
    assert!(
        !uat.sees("_score"),
        "chips alone match in filter context: nothing was scored"
    );
    assert!(
        !uat.sees("_index"),
        "every hit of this tab comes from the index it was opened on"
    );
    uat.scroll_until("paid", "lines", true);
    for other in ["open", "shipped", "cancelled"] {
        assert!(!uat.sees_exactly(other), "no {other} order is listed");
    }
    uat.shot("paid-orders-of-42");

    uat.click(&format!("{} shop-customers", icons::TABLE));
    uat.wait_for("1000 rows in", ANSWER);
    uat.click_hint("Search all fields");
    uat.type_text("Gent");
    uat.key(egui::Key::Enter);
    uat.wait_for(" rows in", ANSWER);
    assert!(!uat.sees("1000 rows in"), "the customers are narrowed");
    assert!(!uat.sees("(0 rows)"), "Gent has customers");
    assert!(
        uat.sees("_score"),
        "the search ranked these hits, so its score is a column"
    );
    for other in ["Antwerpen", "Brussel", "Leuven", "Brugge", "Liège", "Namur"] {
        assert!(!uat.sees_exactly(other), "no customer in {other} is listed");
    }
    uat.shot("customers-in-gent");
}

// the hit a user clicks is read beside the grid as the document it is: its fields on lines of their
// own and the fixture's nested `lines` array as a table of the items it holds.
#[test]
#[ignore]
fn a_picked_hit_reads_as_a_document_beside_the_grid() {
    let Some(profile) = search_profile() else {
        return;
    };
    let mut uat = Uat::start(
        "a_picked_hit_reads_as_a_document_beside_the_grid",
        &[profile],
    );
    uat.click("Search");
    uat.wait_for("shop-orders-", ANSWER);
    uat.click(&format!("{} shop-orders-2026", icons::TABLE));
    uat.wait_for("1000 rows in", ANSWER);

    uat.click_containing("paid");
    uat.wait_for("lines [", ANSWER);
    for field in ["created:", "customer_id:", "status:", "total:"] {
        assert!(uat.sees(field), "{field} is a line of the document");
    }
    for key in ["sku", "qty"] {
        assert!(uat.sees_exactly(key), "the subtable of `lines` names {key}");
    }
    uat.shot("document-pane");
}
