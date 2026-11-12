//! Following a foreign key from a cell: to the row it points at, or to the rows that point at it.

use crate::db::catalog::ForeignKey;
use crate::model::result::ResultSet;
use crate::sql::table_query::{Filter, TableQuery};
use crate::ui::details_view::Details;
use crate::ui::grid::GridLink;
use crate::ui::tabs::Tab;

use super::{App, ResultsTab, set_of};

/// Where a menu entry leads: a table, and the pairs of (column of the set on screen, column there)
/// the rows are narrowed by.
pub(super) struct Target {
    /// Schema of the table the entry opens.
    schema: String,
    /// Name of the table the entry opens.
    table: String,
    /// Column of the set on screen, and the column of the target it must equal.
    pairs: Vec<(usize, String)>,
}

/// The menu entries a table tab's cells offer and where each leads; `grid[i]` leads to `targets[i]`.
#[derive(Default)]
pub(super) struct Follows {
    /// The entries as the grid draws them.
    pub(super) grid: Vec<GridLink>,
    /// The destination of each entry.
    pub(super) targets: Vec<Target>,
}

/// The entries for the set in `slot` of `tab`: `Go to referenced row` for each foreign key the table
/// has and `Referencing rows` for each one other tables have on it, as far as the details of the
/// table are in and the set holds every column of the key. Anything else has none.
pub(super) fn follows_of(tab: &Tab, slot: ResultsTab, set: &ResultSet) -> Follows {
    let mut follows = Follows::default();
    let (ResultsTab::Set(_), Some(Details::Ready(details))) = (slot, &tab.details) else {
        return follows;
    };
    if tab.table().is_none() {
        return follows;
    }
    for (keys, label) in [
        (&details.references, "Go to referenced row"),
        (&details.referenced_by, "Referencing rows"),
    ] {
        for key in keys {
            add(&mut follows, set, key, label);
        }
    }
    follows
}

/// Adds the entry of `key` when every column of it on this side is in `set`.
fn add(follows: &mut Follows, set: &ResultSet, key: &ForeignKey, label: &str) {
    let Some((schema, table)) = key.table.split_once('.') else {
        return;
    };
    let mut pairs = Vec::new();
    for (here, there) in &key.pairs {
        let Some(col) = set
            .columns()
            .iter()
            .position(|column| column.name.eq_ignore_ascii_case(here))
        else {
            return;
        };
        pairs.push((col, there.clone()));
    }
    let mut text = format!("{label}: {}", key.table);
    if follows.grid.iter().any(|link| link.label == text) {
        text = format!("{text} ({})", key.name);
    }
    follows.grid.push(GridLink {
        cols: pairs.iter().map(|(col, _)| *col).collect(),
        label: text,
    });
    follows.targets.push(Target {
        schema: schema.to_owned(),
        table: table.to_owned(),
        pairs,
    });
}

impl App {
    /// A click on entry `link` of a cell menu on source row `row`: the table it leads to gets a tab
    /// whose chips are the key's columns equal to the cells of that row, and the tab runs. A row
    /// with a NULL in the key leads nowhere.
    pub(super) fn follow_link(&mut self, slot: ResultsTab, link: usize, row: usize) {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(table), Some(set)) =
            (tab.profile_id, tab.table(), set_of(tab, slot))
        else {
            return;
        };
        let follows = follows_of(tab, slot, set);
        let Some(target) = follows.targets.get(link) else {
            // The entry after the foreign keys is the kill entry of an Activity result.
            if link == follows.targets.len() {
                self.kill_session(slot, row);
            }
            return;
        };
        let mut query = TableQuery::new(&table.database, &target.schema, &target.table);
        for (col, there) in &target.pairs {
            let (Some(value), Some(column)) = (set.cell(row, *col), set.columns().get(*col)) else {
                return;
            };
            query.filters.push(Filter::on_value(
                there,
                &column.type_name,
                Some(value),
                false,
            ));
        }
        // `open_table` shows a tab that already browses the table with its old chips: they are replaced.
        let filters = query.filters.clone();
        self.tabs.open_table(profile_id, query);
        if let Some(opened) = self.tabs.active().table_mut() {
            opened.filters = filters;
        }
        self.run_table_query();
    }
}
