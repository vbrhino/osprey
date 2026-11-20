//! The query log of the current database: filter, favorites, load and re-run.

use crate::store::history::HistoryEntry;
use crate::ui::icons;
use crate::ui::theme;

/// What the star of a row that is not a favorite is called.
const FAVORITE: &str = "Favorite";

/// What the star of a row that is a favorite is called.
const UNSTAR: &str = "Remove favorite";

/// Characters of SQL a row shows before its preview ends in `…`.
const PREVIEW_CHARS: usize = 60;

/// Shown in the filter box while it is empty.
const FILTER_HINT: &str = "filter queries";

/// Shown where the rows would be while this database has no queries yet.
const EMPTY: &str = "No queries yet on this database";

/// Context menu entry that removes one entry from the history.
const DELETE: &str = "Delete";

/// Widest the hover card of a row gets before its SQL wraps.
const HOVER_WIDTH: f32 = 400.0;

// A minute, an hour, a day and a week in milliseconds.
const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
/// A day in milliseconds: what the age of a row counts in.
pub(crate) const DAY_MS: i64 = 24 * HOUR_MS;
const WEEK_MS: i64 = 7 * DAY_MS;

/// What the app should do because of what the user did in the panel.
pub enum HistoryAction {
    /// Put this SQL in the editor.
    Load(String),
    /// Run this SQL now.
    Run(String),
    /// Star or un-star `id`.
    SetFavorite {
        /// Entry whose star changes.
        id: i64,
        /// The star to give it.
        favorite: bool,
    },
    /// Remove `id` from the history.
    Delete(i64),
    /// The filter text changed; reload the list with [`HistoryPanel::filter`].
    FilterChanged,
}

/// One entry together with the preview computed for it, so no frame reformats SQL.
struct Row {
    entry: HistoryEntry,
    preview: String,
}

/// The history of one database: a filter box and one row per entry, favorites above the rest.
#[derive(Default)]
pub struct HistoryPanel {
    filter: String,
    rows: Vec<Row>,
}

impl HistoryPanel {
    /// A panel with an empty filter and no entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// The text in the filter box, for the app to reload the list with.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// The list to draw: every preview is computed here, once, and kept next to its entry.
    pub fn set_entries(&mut self, entries: Vec<HistoryEntry>) {
        self.rows = entries
            .into_iter()
            .map(|entry| Row {
                preview: preview(&entry.sql, PREVIEW_CHARS),
                entry,
            })
            .collect();
    }

    /// The filter box and the rows; returns the one thing the user did this frame, if anything.
    pub fn show(&mut self, ui: &mut egui::Ui, now_ms: i64) -> Option<HistoryAction> {
        let edited = ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text(FILTER_HINT)
                .desired_width(f32::INFINITY),
        );
        let filter_action = edited.changed().then_some(HistoryAction::FilterChanged);

        let row_action = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.rows.is_empty() {
                    ui.weak(EMPTY);
                    return None;
                }
                let mut row_action = None;
                for row in &self.rows {
                    row_action = row_action.or(show_row(ui, row, now_ms));
                }
                row_action
            })
            .inner;

        filter_action.or(row_action)
    }
}

/// One row: its star, its preview with the full SQL on hover, how often it ran and when.
///
/// A double click also counts as a click, so `Run` is asked for before `Load`; the click that
/// opens the double click still loads the SQL into the editor one frame earlier.
fn show_row(ui: &mut egui::Ui, row: &Row, now_ms: i64) -> Option<HistoryAction> {
    let favorite = row.entry.favorite;
    let mut action = None;

    ui.horizontal(|ui| {
        let name = if favorite { UNSTAR } else { FAVORITE };
        // The colour of the glyph is the state of the star, which a button of a plain `&str` icon
        // cannot carry, so this row names its own button the way [`crate::ui::theme::icon_button`] does.
        let star = if favorite {
            egui::RichText::new(icons::STAR).color(ui.visuals().selection.stroke.color)
        } else {
            egui::RichText::new(icons::STAR).weak()
        };
        let star = ui.button(star).on_hover_text(name);
        star.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
        if star.clicked() {
            action = Some(HistoryAction::SetFavorite {
                id: row.entry.id,
                favorite: !favorite,
            });
        }

        let response = ui
            .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak(relative_time(now_ms, row.entry.last_run));
                ui.weak(format!("{}×", row.entry.run_count));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    theme::clickable(
                        ui.add(
                            egui::Label::new(&row.preview)
                                .truncate()
                                .selectable(false)
                                .sense(egui::Sense::click()),
                        ),
                    )
                    .on_hover_ui(|ui| {
                        ui.set_max_width(HOVER_WIDTH);
                        ui.label(&row.entry.sql);
                    })
                })
                .inner
            })
            .inner;
        if response.double_clicked() {
            action = Some(HistoryAction::Run(row.entry.sql.clone()));
        } else if response.clicked() {
            action = Some(HistoryAction::Load(row.entry.sql.clone()));
        }
        response.context_menu(|ui| {
            if ui.button(DELETE).clicked() {
                action = Some(HistoryAction::Delete(row.entry.id));
                ui.close();
            }
        });
    });

    action
}

/// One line of at most `max_chars` characters: whitespace runs collapsed, `…` when cut.
pub fn preview(sql: &str, max_chars: usize) -> String {
    let mut line = String::new();
    for word in sql.split_whitespace() {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    let mut characters = line.chars();
    let text: String = characters.by_ref().take(max_chars).collect();
    if characters.next().is_some() {
        format!("{text}…")
    } else {
        text
    }
}

/// How long ago `then_ms` was for `now_ms`: `just now`, `N min ago`, `N h ago`, `N d ago`, else the
/// UTC date `YYYY-MM-DD`. A time still ahead reads `just now`; a timestamp too far out for chrono
/// to hold reads `long ago`.
pub fn relative_time(now_ms: i64, then_ms: i64) -> String {
    let elapsed = now_ms.saturating_sub(then_ms);
    if elapsed < MINUTE_MS {
        return "just now".to_owned();
    }
    if elapsed < HOUR_MS {
        return format!("{} min ago", elapsed / MINUTE_MS);
    }
    if elapsed < DAY_MS {
        return format!("{} h ago", elapsed / HOUR_MS);
    }
    if elapsed < WEEK_MS {
        return format!("{} d ago", elapsed / DAY_MS);
    }
    chrono::DateTime::from_timestamp_millis(then_ms)
        .map(|then| then.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "long ago".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    fn long_entry() -> HistoryEntry {
        HistoryEntry {
            id: 1,
            sql: format!("SELECT {}", "column_name, ".repeat(40)),
            last_run: 0,
            run_count: 7,
            favorite: false,
        }
    }

    // A preview added before the right-aligned labels takes the whole row and runs into the
    // run count; a long query must end in … left of it, with the full SQL on hover.
    #[test]
    fn a_long_query_ends_left_of_the_run_count() {
        let sql = long_entry().sql;
        assert!(sql.chars().count() > 400);
        let mut panel = HistoryPanel::new();
        panel.set_entries(vec![long_entry()]);
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(300.0, 200.0))
            .with_context_setup(crate::ui::theme::install)
            .build_ui_state(
                |ui, panel: &mut HistoryPanel| {
                    panel.show(ui, 0);
                },
                panel,
            );
        harness.run_steps(2);

        let count = harness.get_by_label("7×").rect();
        let preview_rect = harness.get_by_label_contains("SELECT column_name").rect();
        assert!(
            preview_rect.right() <= count.left(),
            "preview {preview_rect:?} overlaps count {count:?}"
        );

        harness.get_by_label_contains("SELECT column_name").hover();
        harness.run_steps(15);
        harness.get_by_label(&sql);
    }

    // A preview built by replacing newlines, or without trimming, leaves a multi-line query showing
    // blank runs in the row, so the panel spends its rows on whitespace instead of SQL.
    #[test]
    fn preview_collapses_every_whitespace_run_and_trims() {
        assert_eq!(preview("  SELECT   1\n\nFROM\tt  ", 100), "SELECT 1 FROM t");
        assert_eq!(preview("\n\tGO\n", 100), "GO");
        assert_eq!(preview("", 100), "");
    }

    // Slicing at max_chars bytes cuts a multi-byte character in half, or panics on a slice boundary
    // inside one; the ellipsis belongs behind the cut, not on top of its last character.
    #[test]
    fn preview_cuts_at_max_chars_characters_not_bytes() {
        assert_eq!(
            preview("SELECT 1", 8),
            "SELECT 1",
            "exactly max stays whole"
        );
        assert_eq!(preview("SELECT 12", 8), "SELECT 1…");
        assert_eq!(preview("SELECT 'héllo €' FROM t", 12), "SELECT 'héll…");
        assert_eq!(preview("SELECT 日本語", 6), "SELECT…");
    }

    // every rung of the ladder has two boundaries: 59 s vs 1 min, 59 min vs 1 h, 23 h vs 1 d,
    // 6 d vs 7 d. An off-by-one, a rounded division, or a negative difference that is not caught
    // shows "0 min ago", the wrong unit, or "-5 min ago".
    #[test]
    fn relative_time_climbs_from_just_now_to_days_on_its_boundaries() {
        let now = 1_700_000_000_000;
        for (elapsed, expected) in [
            (0, "just now"),
            (MINUTE_MS - 1, "just now"),
            (-5 * MINUTE_MS, "just now"),
            (MINUTE_MS, "1 min ago"),
            (2 * MINUTE_MS + 30_000, "2 min ago"),
            (HOUR_MS - 1, "59 min ago"),
            (HOUR_MS, "1 h ago"),
            (DAY_MS - 1, "23 h ago"),
            (DAY_MS, "1 d ago"),
            (WEEK_MS - 1, "6 d ago"),
        ] {
            assert_eq!(relative_time(now, now - elapsed), expected, "{elapsed} ms");
        }
    }

    // past a week the row shows the date of the entry itself: the local date, or the date of `now`,
    // puts the query on another day than the server ran it.
    #[test]
    fn relative_time_past_a_week_shows_the_utc_date_of_the_entry() {
        let then = chrono::DateTime::parse_from_rfc3339("2024-03-05T23:30:00Z")
            .expect("date")
            .timestamp_millis();

        assert_eq!(relative_time(then + WEEK_MS, then), "2024-03-05");
        assert_eq!(relative_time(then + 400 * DAY_MS, then), "2024-03-05");
    }

    // a timestamp chrono cannot hold, from a corrupt row or a hand-edited store, must not take the
    // panel down every frame: the date branch has no unwrap on its fallback.
    #[test]
    fn relative_time_dates_a_timestamp_chrono_cannot_hold() {
        assert_eq!(relative_time(0, i64::MIN), "long ago");
    }
}
