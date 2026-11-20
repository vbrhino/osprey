//! Asking before a table-tab run reads a whole big table: what the server can reach through an
//! index, and the reason a run that cannot is worth asking about.

use crate::db::catalog::quote_ident;
use crate::model::filter::{Filter, FilterOp};
use crate::sql::table_query::TableQuery;

/// The columns that lead a usable rowstore index of one table, and whether it is a clustered columnstore.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexLeads {
    /// Columns that are the first key column of a usable rowstore index.
    pub columns: Vec<String>,
    /// The table is held by a clustered columnstore, for which a scan is the normal way in.
    pub columnstore: bool,
}

impl IndexLeads {
    /// Whether `column` leads one of these indexes; the server spells names in any case.
    fn leads(&self, column: &str) -> bool {
        self.columns
            .iter()
            .any(|lead| lead.eq_ignore_ascii_case(column))
    }
}

/// What one table holds and how it is indexed: the reading the guard asks for once per table tab.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableFacts {
    /// Rows of the table; None when the server would not say.
    pub rows: Option<u64>,
    /// The columns that lead a usable index, and whether a columnstore holds the table.
    pub leads: IndexLeads,
}

/// Why `query` on a table of `rows` rows whose index-leading columns are `leads` may scan it all;
/// None when it can seek, the table is small, or `threshold` is 0.
pub fn slow_reason(
    query: &TableQuery,
    rows: Option<u64>,
    leads: &IndexLeads,
    threshold: u64,
) -> Option<String> {
    if threshold == 0 || leads.columnstore || !rows.is_some_and(|rows| rows >= threshold) {
        return None;
    }
    let filtering = query.filters.iter().any(|filter| filter.in_query());
    if query.order.is_none() && !filtering {
        return None;
    }
    let seeking = query
        .order
        .as_ref()
        .is_some_and(|(column, _)| leads.leads(column))
        || query
            .filters
            .iter()
            .any(|filter| filter.in_query() && filter.seekable(leads));
    if seeking {
        return None;
    }
    let table = format!(
        "{}.{}.{}",
        quote_ident(&query.database),
        quote_ident(&query.schema),
        quote_ident(&query.table)
    );
    let why = match &query.order {
        Some((column, _)) if !filtering => {
            let column = quote_ident(column);
            format!("sorting on {column} reads all of them: no index starts with {column}")
        }
        Some((column, _)) => format!(
            "sorting on {} reads all of them, and no filter can use an index",
            quote_ident(column)
        ),
        None => "no filter can use an index: every one reads the whole table".to_owned(),
    };
    Some(format!(
        "{table} holds {} rows: {why}",
        rows_text(rows.unwrap_or_default())
    ))
}

impl Filter {
    /// Whether this filter reaches the query at all: an empty value filters on nothing.
    fn in_query(&self) -> bool {
        matches!(self.op, FilterOp::IsNull | FilterOp::IsNotNull) || !self.value.is_empty()
    }

    /// Whether the server can find this filter's rows through an index on its column: a leading
    /// wildcard, a negation or a not-null test reads the table whatever the column is indexed by.
    fn seekable(&self, leads: &IndexLeads) -> bool {
        !matches!(
            self.op,
            FilterOp::Like | FilterOp::NotEquals | FilterOp::IsNotNull
        ) && leads.leads(&self.column)
    }
}

/// How the guard spells a row count: `2.0M`, `900k`, or the number itself below a thousand.
fn rows_text(rows: u64) -> String {
    const UNITS: [(u64, char); 3] = [(1_000_000_000, 'B'), (1_000_000, 'M'), (1_000, 'k')];
    for &(scale, unit) in &UNITS {
        if rows >= scale {
            let tenths = (rows % scale) * 10 / scale;
            return format!("{}.{tenths}{unit}", rows / scale);
        }
    }
    rows.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A query on `shop.sales.orders`, ordered on `column` when there is one.
    fn query(column: Option<&str>) -> TableQuery {
        let mut query = TableQuery::new("shop", "sales", "orders");
        query.order = column.map(|column| (column.to_owned(), false));
        query
    }

    /// Index facts leading with `columns`.
    fn leads(columns: &[&str]) -> IndexLeads {
        IndexLeads {
            columns: columns.iter().map(|column| (*column).to_owned()).collect(),
            columnstore: false,
        }
    }

    /// The verdict on `query` over a table of `rows` rows at the default threshold.
    fn reason(query: &TableQuery, rows: Option<u64>, leads: &IndexLeads) -> Option<String> {
        slow_reason(query, rows, leads, 1_000_000)
    }

    /// A filter as the filter bar holds it: `column`, that type's default operator, and `value`.
    fn filter(column: &str, type_name: &str, value: &str) -> Filter {
        let mut filter = Filter::new(column, type_name);
        filter.value = value.to_owned();
        filter
    }

    // sorting on a column no index leads with is the click that reads a whole production table
    // before its first row; the same click on a leading column is free.
    #[test]
    fn a_sort_asks_when_no_index_starts_with_its_column() {
        let asked = reason(&query(Some("note")), Some(2_000_000), &leads(&["id"])).unwrap();
        assert!(asked.contains("[note]"), "{asked}");
        assert!(asked.contains("[shop].[sales].[orders]"), "{asked}");
        assert!(asked.contains("2.0M rows"), "{asked}");
        assert_eq!(
            reason(&query(Some("id")), Some(2_000_000), &leads(&["ID"])),
            None,
            "an index leads with id, however the query spells it"
        );
    }

    // a bare browse of the same big table stops at its TOP: a guard that asks without a sort or a
    // filter asks on every click that opens a table.
    #[test]
    fn opening_a_big_table_asks_nothing() {
        assert_eq!(reason(&query(None), Some(2_000_000), &leads(&["id"])), None);
    }

    // `LIKE '%v%'`, `<>` and `IS NOT NULL` read the table whatever indexes its column has: a guard
    // that only looks at the column lets a whole scan through on an indexed column.
    #[test]
    fn a_leading_wildcard_or_a_negation_asks_even_on_an_indexed_column() {
        let mut query = query(None);
        query.filters = vec![filter("id", "int", "7")];
        assert_eq!(reason(&query, Some(2_000_000), &leads(&["id"])), None);
        for op in [FilterOp::Like, FilterOp::NotEquals, FilterOp::IsNotNull] {
            let mut chip = filter("id", "int", "7");
            chip.op = op;
            query.filters = vec![chip];
            assert!(
                reason(&query, Some(2_000_000), &leads(&["id"])).is_some(),
                "{op:?} on a leading column"
            );
        }
    }

    // the filters are ANDed and the sort rides on what is left: one filter that can seek already
    // trims the rows, so warning for the others, or for the order over them, asks about a query
    // the server finishes in a ms.
    #[test]
    fn one_seekable_filter_silences_the_others_and_the_sort() {
        let mut query = query(None);
        query.filters = vec![filter("note", "nvarchar", "ab"), filter("id", "int", "7")];
        assert_eq!(reason(&query, Some(2_000_000), &leads(&["id"])), None);
        query.order = Some(("note".to_owned(), false));
        assert_eq!(
            reason(&query, Some(2_000_000), &leads(&["id"])),
            None,
            "the order runs over the thousand rows the seek already found"
        );
    }

    // `IS NULL` reaches its rows through an index on its own column and through no index on another
    // one: judging it like `IS NOT NULL`, which can only scan, stays silent about the scan it cannot
    // avoid and asks about the seek it can.
    #[test]
    fn is_null_asks_only_where_its_column_leads_no_index() {
        let mut query = query(None);
        for (op, column, asks) in [
            (FilterOp::IsNull, "id", false),
            (FilterOp::IsNull, "note", true),
            (FilterOp::IsNotNull, "id", true),
        ] {
            let mut chip = filter(column, "int", "");
            chip.op = op;
            query.filters = vec![chip];
            assert_eq!(
                reason(&query, Some(2_000_000), &leads(&["id"])).is_some(),
                asks,
                "{op:?} on {column}"
            );
        }
    }

    // a filter that is still being typed is not in the query: counting it as a reason asks about
    // the bare browse the user is running.
    #[test]
    fn an_empty_filter_asks_nothing() {
        let mut query = query(None);
        query.filters = vec![Filter::new("note", "nvarchar")];
        assert_eq!(reason(&query, Some(2_000_000), &leads(&["id"])), None);
    }

    // a clustered columnstore is read by scanning it: asking there asks about the read the
    // storage was chosen for.
    #[test]
    fn a_columnstore_table_asks_nothing() {
        let leads = IndexLeads {
            columns: Vec::new(),
            columnstore: true,
        };
        assert_eq!(reason(&query(Some("note")), Some(2_000_000), &leads), None);
    }

    // no count, a count under the threshold and a threshold of 0 all mean the same to the user:
    // run. Treating an unknown count as a big one asks about tables the guard knows nothing
    // about, and ignoring a 0 asks on every run of someone who turned the guard off.
    #[test]
    fn an_unknown_count_a_small_table_or_a_zero_threshold_asks_nothing() {
        assert_eq!(reason(&query(Some("note")), None, &leads(&["id"])), None);
        assert_eq!(
            reason(&query(Some("note")), Some(999_999), &leads(&["id"])),
            None
        );
        assert_eq!(
            slow_reason(&query(Some("note")), Some(2_000_000), &leads(&["id"]), 0),
            None
        );
    }
}
