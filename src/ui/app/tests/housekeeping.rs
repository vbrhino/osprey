use super::*;

// A start that prunes with `?`, or prunes only the table it started with, leaves the user no window
// at all when the store refuses one of them.
#[test]
fn a_store_that_refuses_one_prune_is_still_pruned_and_started() {
    let store = Store::open_in_memory().expect("store");
    let key = DbKey {
        server_name: "example.test".to_owned(),
        database: "Sales".to_owned(),
    };
    store
        .record_query(&key, "SELECT 1", 1)
        .expect("an old entry");
    store
        .conn()
        .execute(
            "INSERT INTO index_views (server_name, index_name, view_json, updated_at) \
             VALUES ('https://example.test:9200', 'orders', '{}', 1)",
            [],
        )
        .expect("a view left long ago");
    store
        .conn()
        .execute(
            "CREATE TRIGGER index_views_no_delete BEFORE DELETE ON index_views \
             BEGIN SELECT RAISE(ABORT, 'the store is read only'); END",
            [],
        )
        .expect("a trigger refusing every view prune");

    let failures = prune_store(&store);

    assert_eq!(
        failures.len(),
        1,
        "the views are what the store refused: {failures:?}"
    );
    assert!(
        failures[0].starts_with("index views not pruned"),
        "and it is said out loud: {failures:?}"
    );
    assert!(
        store.history(&key, "", 10).expect("history").is_empty(),
        "the history was pruned even though the views were not"
    );

    let (app, _workers) = app_on_workers(Some(store), None);
    assert!(
        app.store.is_some(),
        "the start went on with the store it had"
    );
}
