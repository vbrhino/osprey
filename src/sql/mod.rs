//! The SQL text the app sends: splitting and checking a script, building a table query.

pub mod batch;
pub mod count;
pub mod lex;
pub mod params;
pub mod readonly;
pub mod script_as;
pub mod slow;
pub mod statistics;
pub mod table_query;
