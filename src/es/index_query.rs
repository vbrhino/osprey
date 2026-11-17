//! Turning a search text, filter chips and an order into one Dev Tools `_search` request.

use std::collections::BTreeMap;

use serde_json::{Map, Number, Value, json};

use crate::model::filter::{Filter, FilterOp};
use crate::model::result::{MATCH_END, MATCH_START};
use crate::model::sort::ValueKind;

/// The search over one index: its text, filters, order and size.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexQuery {
    /// The index searched.
    pub index: String,
    /// Free text matched against every field; empty means no text.
    pub search: String,
    /// The filters, all of them ANDed.
    pub filters: Vec<Filter>,
    /// The ordered field and whether it descends.
    pub order: Option<(String, bool)>,
    /// How many documents at most the request asks for.
    pub size: u32,
}

impl IndexQuery {
    /// A search over every document of `index`, size 1000.
    pub fn new(index: &str) -> Self {
        Self {
            index: index.to_owned(),
            search: String::new(),
            filters: Vec::new(),
            order: None,
            size: 1000,
        }
    }

    /// The console request (`GET /<index>/_search` + JSON body); `types` = field → ES mapping type.
    pub fn console(&self, types: &BTreeMap<String, String>) -> Result<String, String> {
        let mut must = Vec::new();
        let mut filter = Vec::new();
        let mut must_not = Vec::new();
        if !self.search.is_empty() {
            must.push(json!({"simple_query_string": {
                "query": self.search,
                "fields": ["*"],
                "default_operator": "and",
                "lenient": true,
            }}));
        }
        for chip in &self.filters {
            let es_type = types.get(&chip.column).map_or("", String::as_str);
            let Some(clause) = clause(chip, es_type)? else {
                continue;
            };
            match chip.op {
                FilterOp::NotEquals | FilterOp::IsNull => must_not.push(clause),
                _ => filter.push(clause),
            }
        }
        let mut body = Map::new();
        body.insert("size".to_owned(), json!(self.size));
        body.insert("track_total_hits".to_owned(), json!(true));
        let query = if must.is_empty() && filter.is_empty() && must_not.is_empty() {
            json!({"match_all": {}})
        } else {
            let mut parts = Map::new();
            for (name, clauses) in [("must", must), ("filter", filter), ("must_not", must_not)] {
                if !clauses.is_empty() {
                    parts.insert(name.to_owned(), Value::Array(clauses));
                }
            }
            json!({"bool": parts})
        };
        body.insert("query".to_owned(), query);
        if !self.search.is_empty() {
            body.insert(
                "highlight".to_owned(),
                json!({
                    "fields": {"*": {}},
                    "require_field_match": false,
                    "fragment_size": 80,
                    "number_of_fragments": 1,
                    "pre_tags": [MATCH_START.to_string()],
                    "post_tags": [MATCH_END.to_string()],
                }),
            );
        }
        if let Some((field, descending)) = &self.order {
            let direction = if *descending { "desc" } else { "asc" };
            body.insert(
                "sort".to_owned(),
                json!([{ sort_field(field, types)?: direction }]),
            );
        }
        let body = serde_json::to_string_pretty(&Value::Object(body))
            .map_err(|error| format!("search body: {error}"))?;
        let body = body
            .replace(MATCH_START, "\\ue000")
            .replace(MATCH_END, "\\ue001");
        Ok(format!("GET /{}/_search\n{body}", self.index))
    }

    /// Clicking a header: ascending, then descending, then no order; another field starts ascending.
    pub fn cycle_order(&mut self, field: &str) {
        self.order = match self.order.take() {
            Some((current, false)) if current == field => Some((current, true)),
            Some((current, true)) if current == field => None,
            _ => Some((field.to_owned(), false)),
        };
    }
}

/// What the user left one index as: the fields its tab draws and the order it draws them in, the
/// chips of its search, and the order its hits come in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexView {
    /// The fields the grid draws, in the order it draws them; a field it names that the index does
    /// not have is simply not drawn.
    pub columns: Vec<String>,
    /// The fields the grid leaves out.
    pub hidden: Vec<String>,
    /// The chips of the search, in the order the bar shows them.
    pub filters: Vec<Filter>,
    /// Field → ES mapping type of every field a chip or the order names: what they are typed by
    /// before the cluster has answered for the index.
    pub types: BTreeMap<String, String>,
    /// The field the hits are ordered by and whether that descends.
    pub order: Option<(String, bool)>,
}

impl IndexView {
    /// The view of `query` as the grid draws its `columns` and leaves out its `hidden` fields, with
    /// the mapping `types` of every field a chip or the order names.
    pub fn of(
        query: &IndexQuery,
        columns: &[String],
        hidden: &[String],
        types: &BTreeMap<String, String>,
    ) -> Self {
        let mut kept = BTreeMap::new();
        let mut keep = |field: &str| {
            if let Some(es_type) = types.get(field) {
                kept.insert(field.to_owned(), es_type.clone());
                // a full-text field sorts on its keyword sub-field, so a view that sorts on one
                // needs that type too, or the reopened index cannot answer its own order
                let keyword = format!("{field}.keyword");
                if let Some(es_type) = types.get(&keyword) {
                    kept.insert(keyword, es_type.clone());
                }
            }
        };
        for chip in &query.filters {
            keep(&chip.column);
        }
        if let Some((field, _)) = &query.order {
            keep(field);
        }
        Self {
            columns: columns.to_vec(),
            hidden: hidden.to_vec(),
            filters: query.filters.clone(),
            types: kept,
            order: query.order.clone(),
        }
    }

    /// This view as the JSON text the store keeps it in.
    pub fn json(&self) -> String {
        let chips = self
            .filters
            .iter()
            .map(|chip| {
                json!({
                    "column": chip.column,
                    "kind": kind_code(chip.kind),
                    "op": op_code(chip.op),
                    "value": chip.value,
                })
            })
            .collect::<Vec<Value>>();
        let order = self
            .order
            .as_ref()
            .map(|(field, descending)| json!({"field": field, "descending": descending}));
        serde_json::to_string(&json!({
            "columns": self.columns,
            "hidden": self.hidden,
            "filters": chips,
            "types": self.types,
            "order": order,
        }))
        .unwrap_or_else(|_| "{}".to_owned())
    }

    /// The view stored as `text`; None for text that is not a view, so an index of a store this
    /// build cannot read opens as one nobody changed.
    pub fn parse(text: &str) -> Option<Self> {
        let stored = serde_json::from_str::<Value>(text).ok()?;
        let list = |field: &str| -> Vec<String> {
            stored
                .get(field)
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        let chips = stored
            .get("filters")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|chip| {
                Some(Filter {
                    column: chip.get("column")?.as_str()?.to_owned(),
                    kind: kind_of(chip.get("kind")?.as_str()?)?,
                    op: op_of(chip.get("op")?.as_str()?)?,
                    value: chip.get("value").and_then(Value::as_str)?.to_owned(),
                })
            })
            .collect();
        let types = stored
            .get("types")
            .and_then(Value::as_object)
            .map(|fields| {
                fields
                    .iter()
                    .filter_map(|(field, es_type)| {
                        Some((field.clone(), es_type.as_str()?.to_owned()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let order = stored.get("order").and_then(|order| {
            Some((
                order.get("field")?.as_str()?.to_owned(),
                order
                    .get("descending")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ))
        });
        Some(Self {
            columns: list("columns"),
            hidden: list("hidden"),
            filters: chips,
            types,
            order,
        })
    }
}

/// The name an operator is stored under.
fn op_code(op: FilterOp) -> &'static str {
    match op {
        FilterOp::Like => "contains",
        FilterOp::Equals => "equals",
        FilterOp::NotEquals => "not-equals",
        FilterOp::AtLeast => "at-least",
        FilterOp::AtMost => "at-most",
        FilterOp::IsNull => "is-null",
        FilterOp::IsNotNull => "is-not-null",
    }
}

/// The operator stored under `code`; None for a name no build wrote.
fn op_of(code: &str) -> Option<FilterOp> {
    Some(match code {
        "contains" => FilterOp::Like,
        "equals" => FilterOp::Equals,
        "not-equals" => FilterOp::NotEquals,
        "at-least" => FilterOp::AtLeast,
        "at-most" => FilterOp::AtMost,
        "is-null" => FilterOp::IsNull,
        "is-not-null" => FilterOp::IsNotNull,
        _ => return None,
    })
}

/// The name a value kind is stored under.
fn kind_code(kind: ValueKind) -> &'static str {
    match kind {
        ValueKind::Text => "text",
        ValueKind::Number => "number",
        ValueKind::Date => "date",
        ValueKind::Bit => "bit",
        ValueKind::Other => "other",
    }
}

/// The value kind stored under `code`; None for a name no build wrote.
fn kind_of(code: &str) -> Option<ValueKind> {
    Some(match code {
        "text" => ValueKind::Text,
        "number" => ValueKind::Number,
        "date" => ValueKind::Date,
        "bit" => ValueKind::Bit,
        "other" => ValueKind::Other,
        _ => return None,
    })
}

/// The operators a chip offers for an ES mapping type, default first.
pub fn operators(es_type: &str) -> &'static [FilterOp] {
    use FilterOp::*;
    match family(es_type) {
        Family::Text | Family::Keyword => &[Like, Equals, NotEquals, IsNull, IsNotNull],
        Family::Number => &[Equals, NotEquals, AtLeast, AtMost, IsNull, IsNotNull],
        Family::Date => &[AtLeast, AtMost, Equals, NotEquals, IsNull, IsNotNull],
        Family::Boolean | Family::Other => &[Equals, NotEquals, IsNull, IsNotNull],
    }
}

/// How an ES mapping type is queried.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Text,
    Keyword,
    Number,
    Date,
    Boolean,
    Other,
}

fn family(es_type: &str) -> Family {
    match es_type {
        "text" | "match_only_text" => Family::Text,
        "keyword" | "constant_keyword" | "wildcard" => Family::Keyword,
        "long" | "integer" | "short" | "byte" | "double" | "float" | "half_float"
        | "scaled_float" | "unsigned_long" => Family::Number,
        "date" | "date_nanos" => Family::Date,
        "boolean" => Family::Boolean,
        _ => Family::Other,
    }
}

/// The field to sort on: the field itself, or `<field>.keyword` for full text.
fn sort_field(field: &str, types: &BTreeMap<String, String>) -> Result<String, String> {
    let is_text = types
        .get(field)
        .is_some_and(|es_type| family(es_type) == Family::Text);
    if !is_text {
        return Ok(field.to_owned());
    }
    let keyword = format!("{field}.keyword");
    if types.contains_key(&keyword) {
        Ok(keyword)
    } else {
        Err(format!("\"{field}\" is full text and cannot be sorted"))
    }
}

/// The query clause of a chip; Ok(None) for an empty value of a valued operator.
fn clause(chip: &Filter, es_type: &str) -> Result<Option<Value>, String> {
    let field = chip.column.as_str();
    match chip.op {
        FilterOp::IsNull | FilterOp::IsNotNull => {
            return Ok(Some(json!({"exists": {"field": field}})));
        }
        _ if chip.value.is_empty() => return Ok(None),
        _ => {}
    }
    let family = family(es_type);
    let value = chip.value.as_str();
    let clause = match (family, chip.op) {
        (Family::Text, FilterOp::Like) => {
            json!({"match": {field: {"query": value, "operator": "and"}}})
        }
        (Family::Text, FilterOp::Equals | FilterOp::NotEquals) => {
            json!({"match_phrase": {field: value}})
        }
        (Family::Keyword, FilterOp::Like) => json!({"wildcard": {field: {
            "value": format!("*{}*", escape_wildcard(value)),
            "case_insensitive": true,
        }}}),
        (_, FilterOp::Equals | FilterOp::NotEquals) => {
            json!({"term": {field: typed(chip, family)?}})
        }
        (Family::Number | Family::Date, FilterOp::AtLeast) => {
            json!({"range": {field: {"gte": typed(chip, family)?}}})
        }
        (Family::Number | Family::Date, FilterOp::AtMost) => {
            json!({"range": {field: {"lte": typed(chip, family)?}}})
        }
        _ => {
            return Err(format!(
                "filter on {field}: {:?} is not available for type {es_type}",
                chip.op
            ));
        }
    };
    Ok(Some(clause))
}

/// The chip's value as the JSON value its type takes; Err naming the field when a number or flag is not one.
fn typed(chip: &Filter, family: Family) -> Result<Value, String> {
    let value = chip.value.as_str();
    match family {
        Family::Number => {
            let mut number = chip.clone();
            number.kind = ValueKind::Number;
            number.predicate()?;
            serde_json::from_str::<Number>(value)
                .map(Value::Number)
                .map_err(|_| format!("filter on {}: {value} is not a number", chip.column))
        }
        Family::Boolean => match value {
            "true" | "1" => Ok(Value::Bool(true)),
            "false" | "0" => Ok(Value::Bool(false)),
            _ => Err(format!(
                "filter on {}: {value} is not true or false",
                chip.column
            )),
        },
        _ => Ok(Value::String(value.to_owned())),
    }
}

/// `value` with the characters a wildcard pattern treats as special made literal.
fn escape_wildcard(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars() {
        if matches!(c, '*' | '?' | '\\') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::es::console::{EsRequest, Method};
    use crate::es::reply::shape;
    use serde_json::json;

    fn types(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(field, es_type)| ((*field).to_owned(), (*es_type).to_owned()))
            .collect()
    }

    fn body_of(request: &str) -> Value {
        let (line, body) = request.split_once('\n').expect("request has a body");
        assert!(line.starts_with("GET /"));
        serde_json::from_str(body).expect("body is JSON")
    }

    fn chip(field: &str, es_type: &str, op: FilterOp, value: &str) -> Filter {
        let mut chip = Filter::new(field, es_type);
        chip.op = op;
        chip.value = value.to_owned();
        chip
    }

    fn query_of(chip: Filter, es_type: &str) -> Value {
        let types = types(&[(&chip.column, es_type)]);
        let mut query = IndexQuery::new("orders");
        query.filters.push(chip);
        body_of(&query.console(&types).expect("console"))["query"].clone()
    }

    // The console of an index tab runs this same body by hand, so it must answer with the columns the
    // tab itself shows: no `_index` for hits of one index, no `_score` for a search that never scored
    // (a filter chip alone), and the score back the moment the box holds text.
    #[test]
    fn the_console_shows_the_columns_of_the_request_it_runs() {
        let columns = |query: IndexQuery| -> Vec<String> {
            let request = query
                .console(&types(&[("status", "keyword")]))
                .expect("console");
            let (_, body) = request.split_once('\n').expect("a body");
            let sets = shape(
                &EsRequest {
                    method: Method::Post,
                    path: "/orders/_search".to_owned(),
                    body: Some(body.to_owned()),
                },
                &json!({"hits": {"hits": [
                    {"_index": "orders", "_id": "1", "_score": 2.5, "_source": {"status": "paid"}}
                ]}}),
            );
            sets[0]
                .columns()
                .iter()
                .map(|column| column.name.clone())
                .collect()
        };
        assert_eq!(columns(IndexQuery::new("orders")), ["status", "_id"]);
        let mut searched = IndexQuery::new("orders");
        searched.search = "paid".to_owned();
        assert_eq!(
            columns(searched),
            ["match", "_score", "status", "_id"],
            "a search marks its matches and scores them"
        );
        let mut filtered = IndexQuery::new("orders");
        filtered
            .filters
            .push(chip("status", "keyword", FilterOp::Like, "pai"));
        assert_eq!(
            columns(filtered),
            ["status", "_id"],
            "a chip alone matches in filter context"
        );
    }

    // A wrong size, missing total hits or a lost match_all would break every unfiltered tab.
    #[test]
    fn plain_query_matches_all() {
        let request = IndexQuery::new("orders").console(&BTreeMap::new()).unwrap();
        assert!(request.starts_with("GET /orders/_search\n{\n  \""));
        assert_eq!(
            body_of(&request),
            json!({"size": 1000, "track_total_hits": true, "query": {"match_all": {}}})
        );
    }

    // Raw private-use tags in the console text render as tofu (and panic kittest); they must be JSON escapes.
    #[test]
    fn console_escapes_the_highlight_tags() {
        let mut query = IndexQuery::new("orders");
        query.search = "paid".to_owned();
        let request = query.console(&BTreeMap::new()).unwrap();
        assert!(request.contains("\\ue000") && request.contains("\\ue001"));
        assert!(!request.contains(MATCH_START) && !request.contains(MATCH_END));
    }

    // Each operator must land in the clause and bucket the architecture table names for its type.
    #[test]
    fn operator_table_clauses() {
        use FilterOp::*;
        let exists = json!({"exists": {"field": "f"}});
        let cases = [
            (
                "text",
                Like,
                "ab",
                json!({"filter": [{"match": {"f": {"query": "ab", "operator": "and"}}}]}),
            ),
            (
                "text",
                Equals,
                "ab",
                json!({"filter": [{"match_phrase": {"f": "ab"}}]}),
            ),
            (
                "text",
                NotEquals,
                "ab",
                json!({"must_not": [{"match_phrase": {"f": "ab"}}]}),
            ),
            (
                "keyword",
                Like,
                "ab",
                json!({"filter": [{"wildcard": {"f": {"value": "*ab*", "case_insensitive": true}}}]}),
            ),
            (
                "keyword",
                Equals,
                "ab",
                json!({"filter": [{"term": {"f": "ab"}}]}),
            ),
            (
                "keyword",
                NotEquals,
                "ab",
                json!({"must_not": [{"term": {"f": "ab"}}]}),
            ),
            ("long", Equals, "5", json!({"filter": [{"term": {"f": 5}}]})),
            (
                "long",
                NotEquals,
                "5",
                json!({"must_not": [{"term": {"f": 5}}]}),
            ),
            (
                "double",
                AtLeast,
                "1.5",
                json!({"filter": [{"range": {"f": {"gte": 1.5}}}]}),
            ),
            (
                "integer",
                AtMost,
                "7",
                json!({"filter": [{"range": {"f": {"lte": 7}}}]}),
            ),
            (
                "date",
                AtLeast,
                "2026-01-01",
                json!({"filter": [{"range": {"f": {"gte": "2026-01-01"}}}]}),
            ),
            (
                "date",
                AtMost,
                "2026-01-01",
                json!({"filter": [{"range": {"f": {"lte": "2026-01-01"}}}]}),
            ),
            (
                "date",
                Equals,
                "2026-01-01",
                json!({"filter": [{"term": {"f": "2026-01-01"}}]}),
            ),
            (
                "boolean",
                Equals,
                "true",
                json!({"filter": [{"term": {"f": true}}]}),
            ),
            (
                "boolean",
                NotEquals,
                "false",
                json!({"must_not": [{"term": {"f": false}}]}),
            ),
            (
                "match_only_text",
                Like,
                "ab",
                json!({"filter": [{"match": {"f": {"query": "ab", "operator": "and"}}}]}),
            ),
            (
                "constant_keyword",
                Equals,
                "ab",
                json!({"filter": [{"term": {"f": "ab"}}]}),
            ),
            (
                "wildcard",
                Like,
                "ab",
                json!({"filter": [{"wildcard": {"f": {"value": "*ab*", "case_insensitive": true}}}]}),
            ),
            (
                "float",
                AtLeast,
                "1.5",
                json!({"filter": [{"range": {"f": {"gte": 1.5}}}]}),
            ),
            (
                "scaled_float",
                Equals,
                "2.5",
                json!({"filter": [{"term": {"f": 2.5}}]}),
            ),
            (
                "unsigned_long",
                AtMost,
                "9",
                json!({"filter": [{"range": {"f": {"lte": 9}}}]}),
            ),
            (
                "date_nanos",
                AtLeast,
                "2026-01-01",
                json!({"filter": [{"range": {"f": {"gte": "2026-01-01"}}}]}),
            ),
            ("", Equals, "x", json!({"filter": [{"term": {"f": "x"}}]})),
            (
                "ip",
                Equals,
                "10.0.0.1",
                json!({"filter": [{"term": {"f": "10.0.0.1"}}]}),
            ),
            ("text", IsNull, "", json!({"must_not": [exists.clone()]})),
            ("long", IsNotNull, "", json!({"filter": [exists]})),
        ];
        for (es_type, op, value, expected) in cases {
            let query = query_of(chip("f", es_type, op, value), es_type);
            assert_eq!(query, json!({"bool": expected}), "{es_type} {op:?}");
        }
    }

    // The search text must be the only `must` clause, with the exact options, and empty inputs add nothing.
    #[test]
    fn search_text_and_empty_chips() {
        let mut query = IndexQuery::new("orders");
        query.search = "foo bar".to_owned();
        query
            .filters
            .push(chip("name", "keyword", FilterOp::Like, ""));
        let body = body_of(&query.console(&BTreeMap::new()).unwrap());
        assert_eq!(
            body["query"],
            json!({"bool": {"must": [{"simple_query_string": {
                "query": "foo bar", "fields": ["*"], "default_operator": "and", "lenient": true
            }}]}})
        );
        query.search.clear();
        let body = body_of(&query.console(&BTreeMap::new()).unwrap());
        assert_eq!(body["query"], json!({"match_all": {}}));
    }

    // Without the highlight block a hit cannot say where it matched; with it on an empty search
    // every document would carry a pointless match column.
    #[test]
    fn only_a_search_text_asks_for_highlights() {
        let mut query = IndexQuery::new("orders");
        query.search = "paid".to_owned();
        let body = body_of(&query.console(&BTreeMap::new()).unwrap());
        assert_eq!(
            body["highlight"],
            json!({
                "fields": {"*": {}},
                "require_field_match": false,
                "fragment_size": 80,
                "number_of_fragments": 1,
                "pre_tags": ["\u{E000}"],
                "post_tags": ["\u{E001}"],
            })
        );
        query.search.clear();
        let body = body_of(&query.console(&BTreeMap::new()).unwrap());
        assert!(body.get("highlight").is_none(), "{body}");
    }

    // Spliced text would break the body or inject clauses; the value must survive as one string.
    #[test]
    fn values_are_json_escaped() {
        let value = "a\"b\\c\nd";
        let types = types(&[("f", "keyword")]);
        let mut query = IndexQuery::new("orders");
        query.search = value.to_owned();
        query
            .filters
            .push(chip("f", "keyword", FilterOp::Equals, value));
        let body = body_of(&query.console(&types).unwrap());
        assert_eq!(body["query"]["bool"]["filter"][0]["term"]["f"], value);
        assert_eq!(
            body["query"]["bool"]["must"][0]["simple_query_string"]["query"],
            value
        );
    }

    // A non-number must not reach the body, and the user must learn which field to fix.
    #[test]
    fn bad_number_names_the_field() {
        let types = types(&[("qty", "long")]);
        let mut query = IndexQuery::new("orders");
        query
            .filters
            .push(chip("qty", "long", FilterOp::Equals, "1; x"));
        let error = query.console(&types).unwrap_err();
        assert!(error.contains("qty"), "{error}");
    }

    // The header click must walk asc → desc → off, and a new field must restart at asc.
    #[test]
    fn cycle_order_walks_three_states() {
        let mut query = IndexQuery::new("orders");
        query.cycle_order("a");
        assert_eq!(query.order, Some(("a".to_owned(), false)));
        query.cycle_order("a");
        assert_eq!(query.order, Some(("a".to_owned(), true)));
        query.cycle_order("a");
        assert_eq!(query.order, None);
        query.cycle_order("a");
        query.cycle_order("b");
        assert_eq!(query.order, Some(("b".to_owned(), false)));
        query.cycle_order("b");
        query.cycle_order("a");
        assert_eq!(query.order, Some(("a".to_owned(), false)));
    }

    // A wrong list, order or family mapping would offer the user an operator ES cannot answer.
    #[test]
    fn operators_per_type_default_first() {
        use FilterOp::*;
        let text = [Like, Equals, NotEquals, IsNull, IsNotNull];
        let number = [Equals, NotEquals, AtLeast, AtMost, IsNull, IsNotNull];
        let date = [AtLeast, AtMost, Equals, NotEquals, IsNull, IsNotNull];
        let other = [Equals, NotEquals, IsNull, IsNotNull];
        let cases: [(&str, &[FilterOp]); 21] = [
            ("text", &text),
            ("match_only_text", &text),
            ("keyword", &text),
            ("constant_keyword", &text),
            ("wildcard", &text),
            ("long", &number),
            ("integer", &number),
            ("short", &number),
            ("byte", &number),
            ("double", &number),
            ("float", &number),
            ("half_float", &number),
            ("scaled_float", &number),
            ("unsigned_long", &number),
            ("date", &date),
            ("date_nanos", &date),
            ("boolean", &other),
            ("ip", &other),
            ("geo_point", &other),
            ("", &other),
            ("object", &other),
        ];
        for (es_type, expected) in cases {
            assert_eq!(operators(es_type), expected, "{es_type}");
        }
    }

    // An operator the type does not offer must be refused, not silently dropped or sent wrong.
    #[test]
    fn unavailable_operator_is_refused_naming_the_field() {
        use FilterOp::*;
        let cases = [
            ("long", Like),
            ("date", Like),
            ("boolean", Like),
            ("boolean", AtLeast),
            ("boolean", AtMost),
            ("text", AtLeast),
            ("keyword", AtMost),
            ("ip", AtLeast),
        ];
        for (es_type, op) in cases {
            let types = types(&[("fld", es_type)]);
            let mut query = IndexQuery::new("orders");
            query.filters.push(chip("fld", es_type, op, "1"));
            let error = query.console(&types).unwrap_err();
            assert!(error.contains("fld"), "{es_type} {op:?}: {error}");
        }
    }

    // A user-typed `*` or `?` must stay literal, or "contains" turns into a pattern.
    #[test]
    fn keyword_contains_escapes_wildcards() {
        let query = query_of(chip("f", "keyword", FilterOp::Like, "a*b?c\\d"), "keyword");
        assert_eq!(
            query["bool"]["filter"][0]["wildcard"]["f"]["value"],
            "*a\\*b\\?c\\\\d*"
        );
    }

    // A flag must map 1/0 like true/false and refuse anything else, naming the field.
    #[test]
    fn boolean_values() {
        for (value, expected) in [("1", true), ("0", false), ("true", true), ("false", false)] {
            let query = query_of(chip("f", "boolean", FilterOp::Equals, value), "boolean");
            assert_eq!(query["bool"]["filter"][0]["term"]["f"], expected, "{value}");
        }
        let types = types(&[("flag", "boolean")]);
        let mut query = IndexQuery::new("orders");
        query
            .filters
            .push(chip("flag", "boolean", FilterOp::Equals, "maybe"));
        assert!(query.console(&types).unwrap_err().contains("flag"));
    }

    // Range and term paths share one number check; none may ship a non-number as a string.
    #[test]
    fn bad_number_refused_for_every_operator() {
        use FilterOp::*;
        let types = types(&[("qty", "long")]);
        for op in [Equals, NotEquals, AtLeast, AtMost] {
            for bad in ["1; x", "abc", "+1", "NaN"] {
                let mut query = IndexQuery::new("orders");
                query.filters.push(chip("qty", "long", op, bad));
                let error = query.console(&types).unwrap_err();
                assert!(error.contains("qty"), "{op:?} {bad}: {error}");
            }
        }
    }

    // Every chip kind must reach its own bucket and the search text its own, all ANDed in order.
    #[test]
    fn search_filters_and_exclusions_combine() {
        let types = types(&[("a", "keyword"), ("n", "long"), ("o", "keyword")]);
        let mut query = IndexQuery::new("orders");
        query.search = "x".to_owned();
        query.filters = vec![
            chip("a", "keyword", FilterOp::Equals, "1"),
            chip("n", "long", FilterOp::AtLeast, "2"),
            chip("o", "keyword", FilterOp::NotEquals, "3"),
            chip("a", "keyword", FilterOp::IsNull, ""),
        ];
        let body = body_of(&query.console(&types).unwrap());
        let bool_query = &body["query"]["bool"];
        assert_eq!(bool_query["must"].as_array().unwrap().len(), 1);
        assert_eq!(
            bool_query["filter"],
            json!([{"term": {"a": "1"}}, {"range": {"n": {"gte": 2}}}])
        );
        assert_eq!(
            bool_query["must_not"],
            json!([{"term": {"o": "3"}}, {"exists": {"field": "a"}}])
        );
    }

    // A chip without a value must add nothing for any valued operator, `NotEquals` included.
    #[test]
    fn empty_value_chips_are_left_out() {
        use FilterOp::*;
        for op in [Like, Equals, NotEquals, AtLeast, AtMost] {
            let mut query = IndexQuery::new("orders");
            query.filters.push(chip("f", "date", op, ""));
            let body = body_of(&query.console(&types(&[("f", "date")])).unwrap());
            assert_eq!(body["query"], json!({"match_all": {}}), "{op:?}");
        }
    }

    // The sort must follow the field's type: plain, keyword sub-field, or refused, next to a filter.
    #[test]
    fn sort_field_by_type() {
        let sort_of = |field: &str, pairs: &[(&str, &str)]| {
            let mut query = IndexQuery::new("orders");
            query.order = Some((field.to_owned(), true));
            query.filters.push(chip("q", "long", FilterOp::Equals, "1"));
            query.console(&types(pairs)).map(|request| {
                let body = body_of(&request);
                assert!(body["query"]["bool"]["filter"].is_array());
                body["sort"].clone()
            })
        };
        let refused = |field: &str| format!("\"{field}\" is full text and cannot be sorted");
        assert_eq!(
            sort_of("title", &[("title", "text"), ("title.keyword", "keyword")]),
            Ok(json!([{"title.keyword": "desc"}]))
        );
        assert_eq!(
            sort_of("title", &[("title", "text")]),
            Err(refused("title"))
        );
        assert_eq!(
            sort_of("title", &[("title", "match_only_text")]),
            Err(refused("title"))
        );
        assert_eq!(
            sort_of("title", &[("title.keyword", "keyword")]),
            Ok(json!([{"title": "desc"}]))
        );
        assert_eq!(
            sort_of("sku", &[("sku", "keyword")]),
            Ok(json!([{"sku": "desc"}]))
        );
        assert_eq!(sort_of("ghost", &[]), Ok(json!([{"ghost": "desc"}])));
    }

    // The body must read `size` from the query, not a literal.
    #[test]
    fn size_is_read_from_the_query() {
        let mut query = IndexQuery::new("orders");
        query.size = 25;
        let body = body_of(&query.console(&BTreeMap::new()).unwrap());
        assert_eq!(body["size"], 25);
    }

    // The store keeps a chip by the name this build gave its operator and its kind: a code written
    // on one side of the pair and read on the other drops that chip from the saved view in silence.
    #[test]
    fn every_chip_and_both_orders_come_back_as_they_went() {
        use FilterOp::*;
        use ValueKind::*;
        let mut view = IndexView::default();
        for op in [Like, Equals, NotEquals, AtLeast, AtMost, IsNull, IsNotNull] {
            for kind in [Text, Number, Date, Bit, Other] {
                let mut chip = Filter::new("f", "keyword");
                chip.op = op;
                chip.kind = kind;
                chip.value = "v".to_owned();
                view.filters.push(chip);
            }
        }
        for descending in [true, false] {
            view.order = Some(("total".to_owned(), descending));
            let back = IndexView::parse(&view.json()).expect("the view reads back");
            assert_eq!(back.order, view.order, "descending {descending}");
            assert_eq!(back.filters, view.filters, "descending {descending}");
        }
    }

    // A view written by a newer build: the chip this build cannot name is left out and the ones it
    // knows survive, so the index still opens with a search instead of no view at all.
    #[test]
    fn a_chip_this_build_cannot_name_is_left_out() {
        let view = IndexView::parse(
            r#"{"filters":[
                 {"column":"a","kind":"text","op":"equals","value":"1"},
                 {"column":"b","kind":"text","op":"regexp","value":"2"}
               ],"order":{"field":"name","descending":true}}"#,
        )
        .expect("a view of a newer build still reads");
        assert_eq!(
            view.filters
                .iter()
                .map(|chip| chip.column.clone())
                .collect::<Vec<String>>(),
            ["a"],
            "the chip with the unknown operator is left out"
        );
        assert_eq!(view.order, Some(("name".to_owned(), true)));
    }

    // A reopened chip and a reopened sort are typed by what the view carries: the type of every
    // field it names, the keyword sub-field of a full-text one, and of no other field. Keeping the
    // whole mapping grows the row with the index; keeping less refuses the index's own search.
    #[test]
    fn the_view_carries_a_type_only_for_the_fields_it_names() {
        let mut query = IndexQuery::new("orders");
        query
            .filters
            .push(chip("status", "keyword", FilterOp::Equals, "paid"));
        query
            .filters
            .push(chip("ghost", "keyword", FilterOp::Equals, "here"));
        query.order = Some(("name".to_owned(), true));
        let view = IndexView::of(
            &query,
            &["total".to_owned()],
            &["secret".to_owned()],
            &types(&[
                ("status", "keyword"),
                ("name", "text"),
                ("name.keyword", "keyword"),
                ("total", "long"),
                ("secret", "keyword"),
            ]),
        );
        assert_eq!(
            view.types
                .iter()
                .map(|(field, es_type)| (field.clone(), es_type.clone()))
                .collect::<Vec<(String, String)>>(),
            [
                // the field the order names, and what a full-text field sorts on
                ("name".to_owned(), "text".to_owned()),
                ("name.keyword".to_owned(), "keyword".to_owned()),
                // the chip
                ("status".to_owned(), "keyword".to_owned())
            ],
            "a field only the grid draws brings no type"
        );
    }
}
