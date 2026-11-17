use super::*;

/// A view of `index` the store saved half a year ago, so the start has something to prune.
fn an_old_view(store: &Store, index: &str) {
    store
        .conn()
        .execute(
            "INSERT INTO index_views (server_name, index_name, view_json, updated_at) \
             VALUES ('https://example.test:9200', ?, '{}', 1)",
            [index],
        )
        .expect("a view left long ago");
}

/// The rows the `index_views` table holds, whatever they say.
fn view_rows(store: &Store) -> i64 {
    store
        .conn()
        .query_row("SELECT count(*) FROM index_views", [], |row| row.get(0))
        .expect("the views the store holds")
}

// A start that stops at the first table it cannot prune, or that ends on the failure, leaves the
// user no window at all; one that swallows it silently leaves a store that keeps growing.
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
    an_old_view(&store, "orders");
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
        "the start says which table it left alone: {failures:?}"
    );
    assert!(
        failures[0].contains("read only"),
        "and carries the store's reason: {failures:?}"
    );
    assert!(
        store.history(&key, "", 10).expect("history").is_empty(),
        "the history was pruned even though the views were not"
    );
    assert_eq!(
        view_rows(&store),
        1,
        "and the refused view is there for the next start to try again"
    );

    let (app, _workers) = app_on_workers(Some(store), None);
    assert!(
        app.store.is_some(),
        "a store that refuses a prune still gets its window: the start does not read the failure \
         as a reason to stop"
    );
}

// Pruning the tables in the other order, or with `?` in front of the second one, loses the views of
// a store whose history is gone: the failure of one table must not reach the other.
#[test]
fn a_store_that_refuses_the_history_prune_still_loses_its_old_views() {
    let store = Store::open_in_memory().expect("store");
    store
        .conn()
        .execute("DROP TABLE history", [])
        .expect("no history to prune");
    an_old_view(&store, "orders");

    let failures = prune_store(&store);

    assert_eq!(
        failures.len(),
        1,
        "the history is what the store refused: {failures:?}"
    );
    assert!(
        failures[0].starts_with("history not pruned"),
        "and it is said with the store's reason: {failures:?}"
    );
    assert_eq!(
        view_rows(&store),
        0,
        "the view the store could prune is gone anyway"
    );
}
