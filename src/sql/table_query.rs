//! Turning a table, its filters and an order into one SELECT the app can run.

use std::iter::Peekable;
use std::str::Chars;

use crate::db::catalog::quote_ident;
use crate::model::sort::{ValueKind, value_kind};

/// How a filter compares its column to its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterOp {
    /// `LIKE '%value%'`.
    Like,
    /// `= value`.
    Equals,
    /// `<> value`.
    NotEquals,
    /// `>= value`.
    AtLeast,
    /// `<= value`.
    AtMost,
    /// `IS NULL`, whatever value the filter happens to hold.
    IsNull,
    /// `IS NOT NULL`, whatever value the filter happens to hold.
    IsNotNull,
}

impl FilterOp {
    /// The SQL of a filter that has a value; `None` for the null tests, spelled by `Filter::predicate`.
    fn operator(self) -> Option<&'static str> {
        match self {
            FilterOp::Like => Some("LIKE"),
            FilterOp::Equals => Some("="),
            FilterOp::NotEquals => Some("<>"),
            FilterOp::AtLeast => Some(">="),
            FilterOp::AtMost => Some("<="),
            FilterOp::IsNull | FilterOp::IsNotNull => None,
        }
    }
}

/// One condition on a column of a table: which column, what kind of value it holds, how and against what.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    /// The column name, unquoted; `predicate` brackets it.
    pub column: String,
    /// The kind of values the column holds, which decides how the value is written into SQL.
    pub kind: ValueKind,
    /// How the column is compared to the value.
    pub op: FilterOp,
    /// The value as typed; empty means the filter is not in the query.
    pub value: String,
}

impl Filter {
    /// A filter on a column of this server type, with that type's default operator and an empty value.
    pub fn new(column: &str, type_name: &str) -> Self {
        let kind = value_kind(type_name);
        let (op, value) = match kind {
            ValueKind::Text => (FilterOp::Like, String::new()),
            ValueKind::Date => (FilterOp::AtLeast, String::new()),
            ValueKind::Bit => (FilterOp::Equals, "1".to_owned()),
            ValueKind::Number | ValueKind::Other => (FilterOp::Equals, String::new()),
        };
        Self {
            column: column.to_owned(),
            kind,
            op,
            value,
        }
    }

    /// A filter for a cell: its value, or the null test when the cell is NULL; `exclude` inverts it.
    pub fn on_value(column: &str, type_name: &str, value: Option<&str>, exclude: bool) -> Self {
        let mut filter = Self::new(column, type_name);
        match value {
            None => {
                filter.op = if exclude {
                    FilterOp::IsNotNull
                } else {
                    FilterOp::IsNull
                }
            }
            Some(value) => {
                filter.op = if exclude {
                    FilterOp::NotEquals
                } else {
                    FilterOp::Equals
                };
                filter.value = value.to_owned();
            }
        }
        filter
    }

    /// The predicate, e.g. `[name] LIKE N'%ab''c%'`; Ok(None) for an empty value of a valued operator.
    pub fn predicate(&self) -> Result<Option<String>, String> {
        let column = quote_ident(&self.column);
        let Some(operator) = self.op.operator() else {
            let test = if self.op == FilterOp::IsNull {
                "NULL"
            } else {
                "NOT NULL"
            };
            return Ok(Some(format!("{column} IS {test}")));
        };
        if self.value.is_empty() {
            return Ok(None);
        }
        let literal = if self.op == FilterOp::Like {
            quoted(&format!("%{}%", self.value), true)
        } else {
            self.literal()?
        };
        Ok(Some(format!("{column} {operator} {literal}")))
    }

    /// The value as a literal of its kind; Err when a Number or Bit value is not one.
    fn literal(&self) -> Result<String, String> {
        match self.kind {
            ValueKind::Text | ValueKind::Other => Ok(quoted(&self.value, true)),
            ValueKind::Date => Ok(quoted(&self.value, false)),
            ValueKind::Number if is_number(&self.value) => Ok(self.value.clone()),
            ValueKind::Bit if matches!(self.value.as_str(), "0" | "1") => Ok(self.value.clone()),
            ValueKind::Number => Err(format!(
                "filter on {}: {} is not a number",
                self.column, self.value
            )),
            ValueKind::Bit => Err(format!(
                "filter on {}: {} is not 0 or 1",
                self.column, self.value
            )),
        }
    }
}

/// `'…'` with every `'` doubled; `N'…'` when the literal has to be Unicode.
fn quoted(value: &str, national: bool) -> String {
    let open = if national { "N'" } else { "'" };
    format!("{open}{}'", value.replace('\'', "''"))
}

/// Whether `value` is one plain decimal number: optional `-`, digits, optional `. digits`,
/// optional `e` exponent; anything else would reach the query as extra tokens.
fn is_number(value: &str) -> bool {
    let mut chars = value.chars().peekable();
    eat(&mut chars, '-');
    if !eat_digits(&mut chars) {
        return false;
    }
    if chars.peek() == Some(&'.') {
        chars.next();
        if !eat_digits(&mut chars) {
            return false;
        }
    }
    if chars.peek().is_some_and(|c| *c == 'e' || *c == 'E') {
        chars.next();
        eat(&mut chars, '+');
        eat(&mut chars, '-');
        if !eat_digits(&mut chars) {
            return false;
        }
    }
    chars.next().is_none()
}

/// Consumes `c` when it comes next.
fn eat(chars: &mut Peekable<Chars<'_>>, c: char) {
    if chars.peek() == Some(&c) {
        chars.next();
    }
}

/// Consumes a run of digits; false when there were none.
fn eat_digits(chars: &mut Peekable<Chars<'_>>) -> bool {
    let mut any = false;
    while chars.next_if(|c| c.is_ascii_digit()).is_some() {
        any = true;
    }
    any
}

/// The query that browses one table: its rows, narrowed by filters, in one column's order.
#[derive(Clone, Debug, PartialEq)]
pub struct TableQuery {
    /// The database the table lives in.
    pub database: String,
    /// The table's schema.
    pub schema: String,
    /// The table's name.
    pub table: String,
    /// How many rows at most the query asks for.
    pub top: u32,
    /// The filters, all of them ANDed.
    pub filters: Vec<Filter>,
    /// The ordered column and whether it descends.
    pub order: Option<(String, bool)>,
}

impl TableQuery {
    /// A query for the first thousand rows of a table, unfiltered and unordered.
    pub fn new(database: &str, schema: &str, table: &str) -> Self {
        Self {
            database: database.to_owned(),
            schema: schema.to_owned(),
            table: table.to_owned(),
            top: 1000,
            filters: Vec::new(),
            order: None,
        }
    }

    /// `SELECT TOP (n) * FROM [db].[s].[t] WHERE p1 AND p2 ORDER BY [c] DESC;`
    pub fn sql(&self) -> Result<String, String> {
        let mut sql = format!(
            "SELECT TOP ({}) * FROM {}.{}.{}",
            self.top,
            quote_ident(&self.database),
            quote_ident(&self.schema),
            quote_ident(&self.table)
        );
        let predicates = self
            .filters
            .iter()
            .map(Filter::predicate)
            .collect::<Result<Vec<Option<String>>, String>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<String>>();
        if !predicates.is_empty() {
            sql.push_str(&format!(" WHERE {}", predicates.join(" AND ")));
        }
        if let Some((column, descending)) = &self.order {
            sql.push_str(&format!(" ORDER BY {}", quote_ident(column)));
            if *descending {
                sql.push_str(" DESC");
            }
        }
        sql.push(';');
        Ok(sql)
    }

    /// Ordering on `column`: ascending, then descending, then off; another column starts ascending.
    pub fn cycle_order(&mut self, column: &str) {
        self.order = match &self.order {
            Some((current, descending)) if current == column => {
                if *descending {
                    None
                } else {
                    Some((column.to_owned(), true))
                }
            }
            _ => Some((column.to_owned(), false)),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the browse query a table click starts from: TOP, the three-part name, one closing semicolon.
    #[test]
    fn a_bare_table_query_selects_its_top_rows() {
        assert_eq!(
            TableQuery::new("shop", "sales", "orders").sql().unwrap(),
            "SELECT TOP (1000) * FROM [shop].[sales].[orders];"
        );
    }

    // one WHERE for all filters with AND between them, and a filter whose value is still empty
    // must drop out instead of becoming `= ''`.
    #[test]
    fn filters_join_with_and_and_empty_ones_drop_out() {
        let mut query = TableQuery::new("shop", "sales", "orders");
        query.filters = vec![
            Filter::on_value("naam", "nvarchar", Some("ada"), false),
            Filter::new("stad", "varchar"),
            Filter::on_value("qty", "int", Some("42"), true),
        ];
        assert_eq!(
            query.sql().unwrap(),
            "SELECT TOP (1000) * FROM [shop].[sales].[orders] WHERE [naam] = N'ada' AND [qty] <> 42;"
        );
        query.filters = vec![Filter::new("stad", "varchar")];
        assert_eq!(
            query.sql().unwrap(),
            "SELECT TOP (1000) * FROM [shop].[sales].[orders];"
        );
    }

    // the order belongs after the filters, and DESC only on the descending pass.
    #[test]
    fn the_order_follows_the_filters() {
        let mut query = TableQuery::new("shop", "sales", "orders");
        query.filters = vec![Filter::on_value("naam", "nvarchar", Some("ada"), false)];
        query.order = Some(("datum".to_owned(), false));
        assert_eq!(
            query.sql().unwrap(),
            "SELECT TOP (1000) * FROM [shop].[sales].[orders] WHERE [naam] = N'ada' ORDER BY [datum];"
        );
        query.order = Some(("datum".to_owned(), true));
        assert!(query.sql().unwrap().ends_with(" ORDER BY [datum] DESC;"));
    }

    // a table or column named with ] closes its own bracket and the rest runs as SQL.
    #[test]
    fn brackets_in_names_are_doubled() {
        let mut query = TableQuery::new("d]", "s]", "t]x");
        query.filters = vec![Filter::on_value("c]]", "int", Some("1"), false)];
        query.order = Some(("c]]".to_owned(), false));
        assert_eq!(
            query.sql().unwrap(),
            "SELECT TOP (1000) * FROM [d]]].[s]]].[t]]x] WHERE [c]]]]] = 1 ORDER BY [c]]]]];"
        );
    }

    // an apostrophe in a value ends the literal and the rest of the value runs as SQL: every kind
    // that quotes has to double it, the date kind included.
    #[test]
    fn apostrophes_in_a_value_are_doubled() {
        let mut filter = Filter::new("name", "nvarchar");
        filter.value = "ab'c".to_owned();
        assert_eq!(
            filter.predicate().unwrap().unwrap(),
            "[name] LIKE N'%ab''c%'"
        );
        filter.op = FilterOp::Equals;
        assert_eq!(filter.predicate().unwrap().unwrap(), "[name] = N'ab''c'");
        let mut date = Filter::new("d", "datetime2");
        date.value = "2026'01'01".to_owned();
        assert_eq!(date.predicate().unwrap().unwrap(), "[d] >= '2026''01''01'");
    }

    // a number is written bare, so a value that is not one number has to be refused before it
    // reaches the query, and the whole query has to refuse to build.
    #[test]
    fn number_values_are_checked_before_they_reach_the_sql() {
        let mut filter = Filter::new("qty", "int");
        for value in ["42", "0", "-1.5", "1e3", "-2E-3"] {
            filter.value = value.to_owned();
            assert_eq!(
                filter.predicate().unwrap().unwrap(),
                format!("[qty] = {value}")
            );
        }
        for value in ["1; DROP", "1 --", "4 2", ".5", "1.", "1e", "-", "0x10", ""] {
            filter.value = value.to_owned();
            if value.is_empty() {
                assert_eq!(filter.predicate().unwrap(), None);
                continue;
            }
            let error = filter.predicate().unwrap_err();
            assert!(error.contains("qty"), "{value}: {error}");
        }
        filter.value = "1; DROP".to_owned();
        let mut query = TableQuery::new("shop", "sales", "orders");
        query.filters = vec![filter];
        assert!(query.sql().unwrap_err().contains("qty"));
    }

    // a bit column takes a bare 0 or 1: any other value is a cast error at the server and a
    // free-form token in the query here.
    #[test]
    fn bit_values_are_limited_to_zero_and_one() {
        let mut filter = Filter::new("actief", "bit");
        assert_eq!(filter.predicate().unwrap().unwrap(), "[actief] = 1");
        filter.value = "2".to_owned();
        assert!(filter.predicate().unwrap_err().contains("actief"));
        filter.value = "true".to_owned();
        assert!(filter.predicate().unwrap_err().contains("actief"));
    }

    // a kind the app does not know still gets a quoted Unicode literal, never a bare token.
    #[test]
    fn other_kinds_quote_their_value() {
        let mut filter = Filter::new("id", "uniqueidentifier");
        filter.value = "12345678-1234-1234-1234-123456789012".to_owned();
        assert_eq!(
            filter.predicate().unwrap().unwrap(),
            "[id] = N'12345678-1234-1234-1234-123456789012'"
        );
    }

    // the null tests carry no value: a value left in the chip from before must not leak into the SQL.
    #[test]
    fn null_filters_ignore_their_value() {
        let mut filter = Filter::on_value("opmerking", "varchar", None, false);
        filter.value = "iets".to_owned();
        assert_eq!(filter.predicate().unwrap().unwrap(), "[opmerking] IS NULL");
        filter.op = FilterOp::IsNotNull;
        assert_eq!(
            filter.predicate().unwrap().unwrap(),
            "[opmerking] IS NOT NULL"
        );
        filter.op = FilterOp::AtMost;
        assert_eq!(
            filter.predicate().unwrap().unwrap(),
            "[opmerking] <= N'iets'"
        );
    }

    // the operator a column starts with: a text chip with an `=` would never match a partial name,
    // a date chip with `=` would match one day.
    #[test]
    fn each_kind_starts_with_its_own_operator() {
        assert_eq!(Filter::new("a", "nvarchar").op, FilterOp::Like);
        assert_eq!(Filter::new("a", "int").op, FilterOp::Equals);
        assert_eq!(Filter::new("a", "uniqueidentifier").op, FilterOp::Equals);
        assert_eq!(Filter::new("a", "datetime2(7)").op, FilterOp::AtLeast);
        assert_eq!(Filter::new("a", "bit").value, "1");
    }

    // a cell filter reads the cell: no value is the null test, exclude is the opposite comparison.
    #[test]
    fn on_value_maps_value_and_exclude_to_an_operator() {
        assert_eq!(
            Filter::on_value("c", "int", None, false).op,
            FilterOp::IsNull
        );
        assert_eq!(
            Filter::on_value("c", "int", None, true).op,
            FilterOp::IsNotNull
        );
        let including = Filter::on_value("c", "int", Some("7"), false);
        assert_eq!(
            (including.op, including.value.as_str()),
            (FilterOp::Equals, "7")
        );
        let excluding = Filter::on_value("c", "int", Some("7"), true);
        assert_eq!(
            (excluding.op, excluding.value.as_str()),
            (FilterOp::NotEquals, "7")
        );
    }

    // clicking a header cycles that column asc → desc → off; another column starts over ascending
    // instead of inheriting the previous column's direction.
    #[test]
    fn order_cycles_per_column() {
        let mut query = TableQuery::new("shop", "sales", "orders");
        query.cycle_order("naam");
        assert_eq!(query.order, Some(("naam".to_owned(), false)));
        query.cycle_order("naam");
        assert_eq!(query.order, Some(("naam".to_owned(), true)));
        query.cycle_order("naam");
        assert_eq!(query.order, None);
        query.cycle_order("naam");
        query.cycle_order("id");
        assert_eq!(query.order, Some(("id".to_owned(), false)));
    }
}
