//! Scenarios on the Redis demo data (`shop:*` keys, loaded by `examples/seed_fixtures.rs`).

use std::time::Duration;

use osprey::store::profiles::{Environment, Kind, Profile};

use crate::support::{Uat, redis_server};

/// How long a scenario waits for the server to answer one step.
const ANSWER: Duration = Duration::from_secs(15);

/// A Redis profile named `name` on the test server, read-only as asked.
fn cache_profile(name: &str, read_only: bool) -> Option<Profile> {
    let mut cfg = redis_server()?;
    cfg.read_only = read_only;
    Some(Profile {
        id: None,
        folder: String::new(),
        name: name.to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        cfg,
        kind: Kind::Redis,
        color: None,
    })
}

/// Opens the `Cache` connection and waits for its key tree to name the `shop` folder.
fn open_cache(uat: &mut Uat) {
    uat.click("Cache");
    uat.wait_for("Disconnect", ANSWER);
    uat.wait_for("shop", ANSWER);
    uat.wait_for_health(ANSWER);
}

// a key of the tree is a value the user wants to read: a click that only selects it, or opens it as
// one blob, hides what a hash holds.
#[test]
#[ignore]
fn a_redis_customer_opens_as_fields_and_values() {
    let Some(profile) = cache_profile("Cache", false) else {
        return;
    };
    let mut uat = Uat::start("a_redis_customer_opens_as_fields_and_values", &[profile]);
    uat.shot("profile-listed");
    open_cache(&mut uat);
    uat.shot("key-tree");

    uat.click_containing("shop");
    uat.wait_for("customer", ANSWER);
    uat.click_containing("customer");
    uat.wait_for("hash", ANSWER);
    uat.shot("customer-folder");

    uat.click("1");
    uat.wait_for("Klant 1", ANSWER);
    assert!(
        uat.sees("HSCAN shop:customer:1 0 COUNT 1000"),
        "the command is folded to one strip"
    );
    assert!(uat.editor_text().is_empty(), "no editor above the grid");
    assert!(
        uat.sees_exactly("field") && uat.sees_exactly("value"),
        "a hash opens as its fields and their values"
    );
    assert!(uat.sees_exactly("name"), "one row per field of the hash");
    uat.shot("customer-opened");
}

// a key is opened to be read, not to be paged through a grid: a string that opens as a one-cell
// table, a ranking that reads as two columns of numbers, and a list whose places are counted from
// one all hide what the key holds.
#[test]
#[ignore]
fn a_key_opens_in_the_shape_of_its_type() {
    let Some(profile) = cache_profile("Cache", false) else {
        return;
    };
    let mut uat = Uat::start("a_key_opens_in_the_shape_of_its_type", &[profile]);
    open_cache(&mut uat);

    uat.click_containing("shop");
    uat.wait_for("config", ANSWER);
    uat.click_containing("config");
    uat.wait_for("feature", ANSWER);
    uat.click_containing("feature");
    uat.wait_for("dark", ANSWER);
    uat.click("dark");
    uat.wait_for("on", ANSWER);
    assert!(uat.sees_exactly("on"), "a string opens as its value");
    assert!(
        !uat.sees_exactly("value"),
        "no grid header stands over the value of a string"
    );
    uat.shot("string-value");

    uat.click_containing("leaderboard");
    uat.wait_for("Klant 12", ANSWER);
    assert_eq!(
        uat.first_text_starting_with("Klant"),
        Some("Klant 12".to_owned()),
        "the ranking starts at its highest score"
    );
    for wanted in ["980", "512", "Klant 48"] {
        assert!(uat.sees_exactly(wanted), "{wanted} is not in the ranking");
    }
    uat.shot("zset-ranking");

    uat.click_containing("cart");
    uat.wait_for("7", ANSWER);
    uat.click("7");
    uat.wait_for("BK-001", ANSWER);
    for index in ["0", "1", "2"] {
        assert!(uat.sees_exactly(index), "the list counts from 0: {index}");
    }
    assert_eq!(
        uat.first_text_starting_with("BK"),
        Some("BK-001".to_owned()),
        "a list reads head to tail"
    );
    uat.shot("list-indexes");
}

// the read-only gate is the only thing between a typed SET and a shared cache: a write that reaches
// the server changes what every other app reads from it.
#[test]
#[ignore]
fn a_read_only_cache_refuses_a_set() {
    let Some(profile) = cache_profile("Cache", true) else {
        return;
    };
    let mut uat = Uat::start("a_read_only_cache_refuses_a_set", &[profile]);
    open_cache(&mut uat);
    uat.shot("connected");

    uat.click_editor();
    uat.type_text("SET shop:config:feature:dark off");
    uat.key(egui::Key::Escape);
    uat.shot("set-typed");

    uat.click("Run");
    uat.wait_for("read-only connection: SET", ANSWER);
    uat.shot("set-refused");

    uat.click("New tab");
    uat.click_editor();
    uat.type_text("GET shop:config:feature:dark");
    uat.key(egui::Key::Escape);
    uat.click("Run");
    uat.wait_for("1 rows in", ANSWER);
    assert!(uat.sees_exactly("on"), "the seeded value is still there");
    assert!(!uat.sees_exactly("off"), "the refused SET changed nothing");
    uat.shot("value-still-on");
}
