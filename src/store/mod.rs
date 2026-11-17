//! The local store: profiles, history and favorite tables in one SQLite file.

pub mod ai;
pub mod db;
pub mod favorites;
pub mod history;
pub mod profiles;
pub mod recents;
pub mod secrets;
pub mod settings;
pub mod tabs;
pub(crate) mod transfer;
pub(crate) mod vault;
pub mod views;
