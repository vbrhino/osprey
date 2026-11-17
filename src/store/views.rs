//! The view the user left each Elasticsearch index in: its columns, filters and sort.

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, params};

use crate::es::index_query::IndexView;
use crate::store::db::{Store, StoreError};

/// Days an index view is kept after the user last left that index the way it is saved.
pub const INDEX_VIEW_RETENTION_DAYS: u32 = 180;

/// Milliseconds in a day.
const DAY_MS: i64 = 86_400_000;

impl Store {
    /// The view saved for `index` on `server_name`; None when none was saved, or when what is
    /// stored is not a view this build reads — the index then opens as it does for anyone who
    /// never changed it.
    pub fn index_view(
        &self,
        server_name: &str,
        index: &str,
    ) -> Result<Option<IndexView>, StoreError> {
        let stored = self
            .conn()
            .query_row(
                "SELECT view_json FROM index_views WHERE server_name = ? AND index_name = ?",
                params![server_name, index],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(stored.as_deref().and_then(IndexView::parse))
    }

    /// Keeps `view` as the way `index` on `server_name` was left, with the moment it was left that
    /// way; saving again overwrites what was there for that index.
    pub fn set_index_view(
        &self,
        server_name: &str,
        index: &str,
        view: &IndexView,
    ) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO index_views (server_name, index_name, view_json, updated_at) \
             VALUES (?, ?, ?, ?) \
             ON CONFLICT (server_name, index_name) DO UPDATE SET \
             view_json = excluded.view_json, updated_at = excluded.updated_at",
            params![server_name, index, view.json(), now_ms()],
        )?;
        Ok(())
    }

    /// Drops the view saved for `index` on `server_name`, so the index opens as it was never
    /// changed; nothing to drop is not an error.
    pub fn clear_index_view(&self, server_name: &str, index: &str) -> Result<(), StoreError> {
        self.conn().execute(
            "DELETE FROM index_views WHERE server_name = ? AND index_name = ?",
            params![server_name, index],
        )?;
        Ok(())
    }

    /// Deletes the views left more than [`INDEX_VIEW_RETENTION_DAYS`] before `now_ms` and returns
    /// how many went: an index the user stopped opening loses its row.
    pub fn prune_index_views(&self, now_ms: i64) -> Result<usize, StoreError> {
        let cutoff =
            now_ms.saturating_sub(i64::from(INDEX_VIEW_RETENTION_DAYS).saturating_mul(DAY_MS));
        Ok(self
            .conn()
            .execute("DELETE FROM index_views WHERE updated_at < ?", [cutoff])?)
    }
}

/// The moment an index was left as it is, in unix milliseconds.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql::table_query::{Filter, FilterOp};

    /// The cluster an index view is saved under.
    const SERVER: &str = "https://example.test:9200";

    /// A view of an index: `columns` shown in their order, `hidden` left out, one chip on `status`
    /// and the hits ordered on `total`.
    fn view(columns: &[&str], hidden: &[&str]) -> IndexView {
        let mut chip = Filter::new("status", "keyword");
        chip.op = FilterOp::Equals;
        chip.value = "paid".to_owned();
        IndexView {
            columns: columns.iter().map(|field| (*field).to_owned()).collect(),
            hidden: hidden.iter().map(|field| (*field).to_owned()).collect(),
            filters: vec![chip],
            types: [(("status").to_owned(), ("keyword").to_owned())].into(),
            order: Some((("total").to_owned(), true)),
        }
    }

    /// Every row the table holds, as "server/index/json", whatever the queries below read.
    fn rows(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare("SELECT server_name || '/' || index_name || '/' || view_json FROM index_views ORDER BY 1")
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("index views")
    }

    /// The indexes the table holds a view for, whatever their row says about when.
    fn indexes(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare("SELECT index_name FROM index_views ORDER BY 1")
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("index views")
    }

    // A view written as one flat string, or read back with its chips or its order dropped, opens
    // the index without what the user left there.
    #[test]
    fn a_view_round_trips_through_the_store() {
        let store = Store::open_in_memory().expect("in memory");
        let wanted = view(&["created", "name", "status"], &["customer_id"]);

        store
            .set_index_view(SERVER, "shop-orders-2026", &wanted)
            .expect("the view is saved");

        assert_eq!(
            store
                .index_view(SERVER, "shop-orders-2026")
                .expect("the view of the index"),
            Some(wanted),
            "columns, hidden fields, chip and order all come back"
        );
        let updated_at: i64 = store
            .conn()
            .query_row(
                "SELECT updated_at FROM index_views WHERE index_name = 'shop-orders-2026'",
                [],
                |row| row.get(0),
            )
            .expect("the row of the index");
        assert!(
            updated_at > 0,
            "the moment it was left is kept: {updated_at}"
        );
    }

    // Keyed on less than the cluster and the index, or on the profile that opened them, one index's
    // columns land on another index and another cluster's view is never found again.
    #[test]
    fn a_view_is_kept_per_cluster_and_index_and_overwritten_by_the_next_one() {
        let store = Store::open_in_memory().expect("in memory");
        store
            .set_index_view(SERVER, "shop-orders-2026", &view(&["name"], &[]))
            .expect("first index");
        store
            .set_index_view(SERVER, "shop-lines-2026", &view(&["sku"], &["qty"]))
            .expect("second index");
        store
            .set_index_view(
                "https://other.test:9200",
                "shop-orders-2026",
                &view(&["total"], &[]),
            )
            .expect("same index on another cluster");

        assert_eq!(
            store
                .index_view(SERVER, "shop-lines-2026")
                .expect("the view of the second index")
                .expect("a view")
                .hidden,
            ["qty"],
            "the second index keeps its own view"
        );
        assert_eq!(
            store
                .index_view("https://other.test:9200", "shop-orders-2026")
                .expect("the view on the other cluster")
                .expect("a view")
                .columns,
            ["total"],
            "another cluster's index is a row of its own"
        );
        assert_eq!(rows(&store).len(), 3, "one row per cluster and index");

        store
            .set_index_view(SERVER, "shop-orders-2026", &view(&["created"], &["name"]))
            .expect("the view saved again");
        assert_eq!(rows(&store).len(), 3, "saving again adds no row");
        assert_eq!(
            store
                .index_view(SERVER, "shop-orders-2026")
                .expect("the view saved again")
                .expect("a view")
                .hidden,
            ["name"],
            "and replaces what was there"
        );
    }

    // Nothing ever dropped a view: a cluster with an index per day grows one row of JSON per index
    // for ever, and the store file with it.
    #[test]
    fn pruning_takes_the_views_left_half_a_year_ago_and_leaves_the_recent_ones() {
        let store = Store::open_in_memory().expect("in memory");
        let now = 1_767_000_000_000_i64;
        for index in [
            "orders-2026-01-01",
            "orders-2026-06-01",
            "orders-2026-06-20",
            "orders-2026-07-01",
        ] {
            store
                .set_index_view(SERVER, index, &view(&["name"], &[]))
                .expect("a view");
        }
        let left = |index: &str, days: i64| {
            store
                .conn()
                .execute(
                    "UPDATE index_views SET updated_at = ? WHERE index_name = ?",
                    params![now - days * DAY_MS, index],
                )
                .expect("a view left that long ago");
        };
        left(
            "orders-2026-01-01",
            i64::from(INDEX_VIEW_RETENTION_DAYS) + 1,
        );
        left(
            "orders-2026-06-01",
            i64::from(INDEX_VIEW_RETENTION_DAYS) - 1,
        );
        left("orders-2026-06-20", i64::from(INDEX_VIEW_RETENTION_DAYS));

        assert_eq!(
            store.prune_index_views(now).expect("pruning"),
            1,
            "only the row past the retention goes"
        );
        assert_eq!(
            indexes(&store),
            [
                "orders-2026-06-01",
                "orders-2026-06-20",
                "orders-2026-07-01",
            ],
            "a view left the day before the cutoff, and one left exactly on it, are kept"
        );
        assert_eq!(
            store.prune_index_views(now).expect("pruning again"),
            0,
            "and the next start finds nothing left to take"
        );
    }

    // A row a hand edit or a newer build left behind read with unwrap panics the app on opening the
    // index, and a clear that deletes on the index name alone drops another cluster's view.
    #[test]
    fn an_unreadable_view_reads_as_none_and_a_clear_takes_only_its_own_row() {
        let store = Store::open_in_memory().expect("in memory");
        store
            .set_index_view(SERVER, "shop-orders-2026", &view(&["name"], &[]))
            .expect("a view");
        store
            .set_index_view(
                "https://other.test:9200",
                "shop-orders-2026",
                &view(&["sku"], &[]),
            )
            .expect("a view on another cluster");
        store
            .conn()
            .execute(
                "UPDATE index_views SET view_json = '{\"columns\": [' WHERE index_name = 'shop-orders-2026' \
                 AND server_name = 'https://example.test:9200'",
                [],
            )
            .expect("a row this build cannot read");

        assert_eq!(
            store
                .index_view(SERVER, "shop-orders-2026")
                .expect("the unreadable row"),
            None,
            "the index opens as one nobody changed"
        );
        assert!(
            store
                .index_view("https://other.test:9200", "shop-orders-2026")
                .expect("the other cluster")
                .is_some(),
            "and its view is untouched"
        );

        store
            .clear_index_view(SERVER, "shop-orders-2026")
            .expect("the view is reset");
        assert_eq!(rows(&store).len(), 1, "only this cluster's row is gone");
        store
            .clear_index_view(SERVER, "never-opened")
            .expect("resetting an index with no view");
    }
}
