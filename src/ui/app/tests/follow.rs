use super::table_tabs::{click_in_results, results_at, right_click_in, table_tab};
use super::*;
use crate::db::catalog::{ForeignKey, TableDetails};
use crate::sql::table_query::TableQuery;
use crate::ui::app::follow::follows_of;
use crate::ui::details_view::Details;
use crate::ui::tabs::TabSource;

/// The link label the menu of a cell on a table tab with `references` offers.
const GO_TO: &str = "Go to referenced row: sales.Customer";

/// A table tab on `dbo.Invoice` (rows `ada`/3 and `bo`/NULL) whose details hold a composite key to
/// `sales.Customer(code, site)`, in another schema.
fn tab_with_key(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    table_tab(app, sent, events);
    app.tabs.active().details = Some(Details::Ready(Box::new(TableDetails {
        references: vec![ForeignKey {
            name: "fk_invoice_customer".to_owned(),
            table: "sales.Customer".to_owned(),
            pairs: vec![
                ("naam".to_owned(), "code".to_owned()),
                ("qty".to_owned(), "site".to_owned()),
            ],
        }],
        ..TableDetails::default()
    })));
}

/// The texts of the results area after a right click on the cell showing `value`.
fn menu_of(app: &mut App, ctx: &egui::Context, value: &str) -> Vec<String> {
    let cell = results_at(app, ctx, value);
    frame_of(|ui| app.show_results(ui), ctx, right_click_in(cell));
    frame_of(|ui| app.show_results(ui), ctx, Vec::new())
}

// A composite key narrowed on one column lands on every row sharing that column; the other tab
// has to carry a chip per column, in the schema of the table at the other end.
#[test]
fn a_composite_key_opens_the_referenced_table_filtered_on_every_column() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_key(&mut app, &sent, &events);
    let ctx = egui::Context::default();

    let cell = results_at(&mut app, &ctx, "ada");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, GO_TO);

    let tab = app.tabs.active();
    assert_eq!(tab.title, "sales.Customer");
    let table = tab.table().expect("a table tab");
    let chips: Vec<_> = table
        .filters
        .iter()
        .map(|f| (f.column.as_str(), f.value.as_str()))
        .collect();
    assert_eq!(
        chips,
        [("code", "ada"), ("site", "3")],
        "one chip per column"
    );
    let sql = "SELECT TOP (1000) * FROM [reporting].[sales].[Customer] \
               WHERE [code] = N'ada' AND [site] = 3;";
    let sent_sql: Vec<_> = sent
        .try_iter()
        .filter_map(|command| match command {
            Command::Execute { sql, .. } => Some(sql),
            _ => None,
        })
        .collect();
    assert_eq!(sent_sql, [sql]);
}

// A NULL in the key points at no row: an entry there would open an unfiltered or empty tab.
#[test]
fn a_key_with_a_null_offers_no_way_to_follow_it() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_key(&mut app, &sent, &events);
    let ctx = egui::Context::default();

    assert!(menu_of(&mut app, &ctx, "ada").iter().any(|t| t == GO_TO));
    let ctx = egui::Context::default();
    let menu = menu_of(&mut app, &ctx, "bo");
    assert!(menu.iter().any(|t| t == "Copy as"), "the menu is open");
    assert!(!menu.iter().any(|t| t == GO_TO), "{menu:?}");
}

// Following the same key twice on the table tab that already shows the target must replace its
// chips, not stack a second pair on the first.
#[test]
fn following_again_replaces_the_chips_of_the_tab_it_reuses() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_with_key(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    let cell = results_at(&mut app, &ctx, "ada");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, GO_TO);
    let tabs = app.tabs.ids().count();
    finish_query(&mut app, &events);
    app.tabs.select(1);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    let ctx = egui::Context::default();
    let cell = results_at(&mut app, &ctx, "ada");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, GO_TO);

    assert_eq!(
        app.tabs.ids().count(),
        tabs,
        "the tab of the target is reused"
    );
    assert_eq!(app.tabs.active().table().unwrap().filters.len(), 2);
}

// The key other tables have on this one is read in the other direction: swapped pairs filter the
// child on the wrong column.
#[test]
fn a_referenced_column_opens_the_rows_that_point_at_it() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);
    app.tabs.active().details = Some(Details::Ready(Box::new(TableDetails {
        referenced_by: vec![ForeignKey {
            name: "fk_line_invoice".to_owned(),
            table: "audit.Line".to_owned(),
            pairs: vec![("qty".to_owned(), "invoice_qty".to_owned())],
        }],
        ..TableDetails::default()
    })));
    let ctx = egui::Context::default();

    let cell = results_at(&mut app, &ctx, "3");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, "Referencing rows: audit.Line");

    let tab = app.tabs.active();
    assert_eq!(tab.title, "audit.Line");
    let chips: Vec<_> = tab
        .table()
        .expect("a table tab")
        .filters
        .iter()
        .map(|f| (f.column.as_str(), f.value.as_str()))
        .collect();
    assert_eq!(chips, [("invoice_qty", "3")]);
    let sent_sql: Vec<_> = sent
        .try_iter()
        .filter_map(|command| match command {
            Command::Execute { sql, .. } => Some(sql),
            _ => None,
        })
        .collect();
    assert_eq!(
        sent_sql,
        ["SELECT TOP (1000) * FROM [reporting].[audit].[Line] WHERE [invoice_qty] = 3;"]
    );
}

// A key with a column the set lacks would filter the target on a value that is not there; names
// match whatever their case, as the server does; two keys to one table stay told apart.
#[test]
fn entries_need_every_key_column_and_keep_apart_keys_to_one_table() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);
    let key = |name: &str, pairs: &[(&str, &str)]| ForeignKey {
        name: name.to_owned(),
        table: "sales.Customer".to_owned(),
        pairs: pairs
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    };
    let tab = app.tabs.active();
    tab.details = Some(Details::Ready(Box::new(TableDetails {
        references: vec![
            key("fk_a", &[("NAAM", "code")]),
            key("fk_b", &[("qty", "site")]),
            key("fk_partial", &[("naam", "code"), ("missing", "site")]),
        ],
        ..TableDetails::default()
    })));
    let slot = ResultsTab::Set(0);

    let follows = follows_of(tab, slot, &tab.sets[0]);
    let labels: Vec<_> = follows.grid.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Go to referenced row: sales.Customer",
            "Go to referenced row: sales.Customer (fk_b)"
        ]
    );
    assert_eq!(follows.grid[0].cols, [0]);
    assert_eq!(follows.grid[1].cols, [1]);

    assert!(
        follows_of(tab, ResultsTab::Plan, &tab.sets[0])
            .grid
            .is_empty()
    );
    tab.source = TabSource::Free;
    assert!(follows_of(tab, slot, &tab.sets[0]).grid.is_empty());
    tab.source = TabSource::Table(TableQuery::new("reporting", "dbo", "Invoice"));
    tab.details = Some(Details::Loading(1));
    assert!(follows_of(tab, slot, &tab.sets[0]).grid.is_empty());
}
