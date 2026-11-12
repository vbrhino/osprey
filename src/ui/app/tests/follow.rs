use super::table_tabs::{click_in_results, results_at, right_click_in, table_tab};
use super::*;
use crate::db::catalog::{ForeignKey, TableDetails};
use crate::ui::details_view::Details;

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
    let table = tab.table.as_ref().expect("a table tab");
    assert_eq!(
        table.filters.len(),
        2,
        "one chip per column of the key: {:?}",
        table.filters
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
    assert_eq!(app.tabs.active().table.as_ref().unwrap().filters.len(), 2);
}
