//! Phosphor icons: the only symbol glyphs the UI draws.
//!
//! The codepoints are the Phosphor *regular* set, which `assets/fonts/Phosphor.ttf` carries and
//! [`crate::ui::theme::fonts`] puts behind both font families.

use crate::store::profiles::Kind;

/// A favourite.
pub const STAR: &str = "\u{E46A}";
/// Pinned to the top.
pub const PUSH_PIN: &str = "\u{E3E2}";
/// Write the result to a file.
pub const EXPORT: &str = "\u{EAF0}";
/// Put it on the clipboard.
pub const COPY: &str = "\u{E1CA}";
/// Something the user should notice.
pub const WARNING: &str = "\u{E4E0}";
/// A database.
pub const DATABASE: &str = "\u{E1DE}";
/// A table.
pub const TABLE: &str = "\u{E476}";
/// Look at it without changing it.
pub const EYE: &str = "\u{E220}";
/// Run it.
pub const PLAY: &str = "\u{E3D0}";
/// Stop the run that is going.
pub const STOP: &str = "\u{E46C}";
/// Narrow the rows down.
pub const FUNNEL: &str = "\u{E266}";
/// Sorted smallest first.
pub const SORT_ASCENDING: &str = "\u{E444}";
/// Sorted largest first.
pub const SORT_DESCENDING: &str = "\u{E446}";
/// An open expander.
pub const CARET_UP: &str = "\u{E13C}";
/// A closed expander, pointing down.
pub const CARET_DOWN: &str = "\u{E136}";
/// A fold-away control, pointing left.
pub const CARET_LEFT: &str = "\u{E138}";
/// A closed expander, pointing right.
pub const CARET_RIGHT: &str = "\u{E13A}";
/// A connection that is closed.
pub const PLUGS: &str = "\u{EB56}";
/// A connection that is open.
pub const PLUGS_CONNECTED: &str = "\u{EB5A}";
/// Read-only: writes are refused.
pub const LOCK: &str = "\u{E2FA}";
/// Settings.
pub const GEAR: &str = "\u{E270}";
/// A secret, or a Redis key.
pub const KEY: &str = "\u{E2D6}";
/// A folder of profiles.
pub const FOLDER: &str = "\u{E24A}";
/// A schema: a folder of objects.
pub const FOLDER_SIMPLE: &str = "\u{E25A}";
/// SQL, or a script.
pub const CODE: &str = "\u{E1BC}";
/// Dismiss what is here.
pub const X: &str = "\u{E4F6}";
/// Add one.
pub const PLUS: &str = "\u{E3D4}";
/// AI.
pub const SPARKLE: &str = "\u{E6A2}";
/// Ask the server again.
pub const ARROW_CLOCKWISE: &str = "\u{E036}";
/// Search.
pub const MAGNIFYING_GLASS: &str = "\u{E30C}";
/// A query tab.
pub const TERMINAL_WINDOW: &str = "\u{EAE8}";
/// A procedure: a command that runs.
pub const TERMINAL: &str = "\u{E47E}";
/// The plan a query takes.
pub const FLOW_ARROW: &str = "\u{E6EC}";
/// Done, or yes.
pub const CHECK: &str = "\u{E182}";
/// A server.
pub const HARD_DRIVES: &str = "\u{E2A0}";
/// What ran before.
pub const CLOCK_COUNTER_CLOCKWISE: &str = "\u{E1A0}";
/// Delete it.
pub const TRASH: &str = "\u{E4A6}";
/// Change it.
pub const PENCIL_SIMPLE: &str = "\u{E3B4}";
/// A function.
pub const FUNCTION: &str = "\u{EBE4}";
/// A list of things.
pub const LIST: &str = "\u{E2F0}";
/// A SQL Server database.
pub const FILE_SQL: &str = "\u{ED4E}";
/// A Redis server.
pub const STACK: &str = "\u{E466}";
/// An Elasticsearch cluster.
pub const BINOCULARS: &str = "\u{EA64}";
/// A Pulsar broker: a topic broadcast to its subscribers.
pub const BROADCAST: &str = "\u{E0F2}";

/// The glyph a datasource of `kind` is drawn with, in the connection tree and in the tab bar.
pub fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Mssql => FILE_SQL,
        Kind::Redis => STACK,
        Kind::Elastic => BINOCULARS,
        Kind::Pulsar => BROADCAST,
    }
}

/// Every icon, so a test can check the shipped fonts carry all of them.
pub const ALL: &[&str] = &[
    STAR,
    PUSH_PIN,
    EXPORT,
    COPY,
    WARNING,
    DATABASE,
    TABLE,
    EYE,
    PLAY,
    STOP,
    FUNNEL,
    SORT_ASCENDING,
    SORT_DESCENDING,
    CARET_UP,
    CARET_DOWN,
    CARET_LEFT,
    CARET_RIGHT,
    PLUGS,
    PLUGS_CONNECTED,
    LOCK,
    GEAR,
    KEY,
    FOLDER,
    FOLDER_SIMPLE,
    CODE,
    X,
    PLUS,
    SPARKLE,
    ARROW_CLOCKWISE,
    MAGNIFYING_GLASS,
    TERMINAL_WINDOW,
    TERMINAL,
    FLOW_ARROW,
    CHECK,
    HARD_DRIVES,
    CLOCK_COUNTER_CLOCKWISE,
    TRASH,
    PENCIL_SIMPLE,
    FUNCTION,
    LIST,
    FILE_SQL,
    STACK,
    BINOCULARS,
    BROADCAST,
];

#[cfg(test)]
mod tests {
    use super::*;

    // An icon const left out of `ALL` never has its codepoint checked against the fonts, so a wrong
    // one ships as a box in the UI: `ALL` has to hold all 44 the card asks for.
    #[test]
    fn all_holds_every_icon_const() {
        assert_eq!(ALL.len(), 44, "{ALL:?}");
    }

    // A codepoint outside the Phosphor range draws a letter or a box where the icon belongs, and a
    // const copied into `ALL` twice hides that one icon is missing.
    #[test]
    fn all_holds_distinct_single_phosphor_glyphs() {
        for icon in ALL {
            let mut chars = icon.chars();
            let glyph = chars.next().expect("an icon");
            assert!(
                chars.next().is_none(),
                "{icon:?} is more than one character"
            );
            assert!(('\u{e000}'..='\u{f8ff}').contains(&glyph), "{icon:?}");
        }
        let distinct: std::collections::BTreeSet<&str> = ALL.iter().copied().collect();
        assert_eq!(distinct.len(), ALL.len(), "{ALL:?}");
    }
}
