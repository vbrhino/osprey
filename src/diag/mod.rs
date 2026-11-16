//! The diagnostic library: named read-only scripts, bundled with the app or dropped by the user in
//! `<data dir>/diagnostics/<engine>/`, described by a header of comment lines.

use std::path::{Path, PathBuf};

use crate::engine::Kind;

/// The scripts compiled into the app: engine, file name and text.
const BUNDLED: &[(Kind, &str, &str)] = &[
    (
        Kind::Redis,
        "slowlog",
        include_str!("../../diagnostics/redis/slowlog.redis"),
    ),
    (
        Kind::Redis,
        "clients",
        include_str!("../../diagnostics/redis/clients.redis"),
    ),
    (
        Kind::Redis,
        "commandstats",
        include_str!("../../diagnostics/redis/commandstats.redis"),
    ),
    (
        Kind::Redis,
        "config",
        include_str!("../../diagnostics/redis/config.redis"),
    ),
    (
        Kind::Elastic,
        "shards",
        include_str!("../../diagnostics/elasticsearch/shards.es"),
    ),
    (
        Kind::Elastic,
        "allocation-explain",
        include_str!("../../diagnostics/elasticsearch/allocation-explain.es"),
    ),
    (
        Kind::Elastic,
        "indices",
        include_str!("../../diagnostics/elasticsearch/indices.es"),
    ),
    (
        Kind::Elastic,
        "nodes",
        include_str!("../../diagnostics/elasticsearch/nodes.es"),
    ),
    (
        Kind::Mssql,
        "activity",
        include_str!("../../diagnostics/mssql/activity.sql"),
    ),
    (
        Kind::Mssql,
        "blocking",
        include_str!("../../diagnostics/mssql/blocking.sql"),
    ),
    (
        Kind::Mssql,
        "index-usage",
        include_str!("../../diagnostics/mssql/index-usage.sql"),
    ),
    (
        Kind::Mssql,
        "locks",
        include_str!("../../diagnostics/mssql/locks.sql"),
    ),
    (
        Kind::Mssql,
        "missing-indexes",
        include_str!("../../diagnostics/mssql/missing-indexes.sql"),
    ),
    (
        Kind::Mssql,
        "open-transactions",
        include_str!("../../diagnostics/mssql/open-transactions.sql"),
    ),
    (
        Kind::Mssql,
        "waits",
        include_str!("../../diagnostics/mssql/waits.sql"),
    ),
    (
        Kind::Mssql,
        "top-queries-cpu",
        include_str!("../../diagnostics/mssql/top-queries-cpu.sql"),
    ),
    (
        Kind::Mssql,
        "top-queries-reads",
        include_str!("../../diagnostics/mssql/top-queries-reads.sql"),
    ),
    (
        Kind::Mssql,
        "database-properties",
        include_str!("../../diagnostics/mssql/database-properties.sql"),
    ),
    (
        Kind::Mssql,
        "query-store-top",
        include_str!("../../diagnostics/mssql/query-store-top.sql"),
    ),
    (
        Kind::Mssql,
        "query-store-regressed",
        include_str!("../../diagnostics/mssql/query-store-regressed.sql"),
    ),
    (
        Kind::Mssql,
        "agent-jobs",
        include_str!("../../diagnostics/mssql/agent-jobs.sql"),
    ),
    (
        Kind::Mssql,
        "deadlocks",
        include_str!("../../diagnostics/mssql/deadlocks.sql"),
    ),
];

/// How the driver writes the SQL Server errors that say the login lacks a permission: 297 (no
/// permission for the action), 300 (a permission was denied on an object), 229 (a permission was
/// denied on an object of a schema).
const PERMISSION_CODES: &[&str] = &["(code: 297,", "(code: 300,", "(code: 229,"];

/// One diagnostic script: what its header says, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// What the palette lists it under, after `Diagnostics: `.
    pub title: String,
    /// The engine it runs on.
    pub engine: Kind,
    /// The permission it needs, named when the server refuses it.
    pub needs: Option<String>,
    /// The column `Compare with previous run` diffs numeric columns by.
    pub delta_key: Option<String>,
    /// The whole script, header included.
    pub text: String,
}

/// Reads the header of `text`, a script of `engine` from a file named `name` (without extension):
/// the comment lines at its top, `-- key: value` for SQL and `# key: value` for Redis and
/// Elasticsearch. A missing title is the file name, a missing engine is `engine`. None when the
/// header names another engine, or one this build does not know.
pub fn parse(text: &str, name: &str, engine: Kind) -> Option<Diagnostic> {
    let marker = comment_marker(engine);
    let mut title = None;
    let mut needs = None;
    let mut delta_key = None;
    let header = text
        .lines()
        .map(str::trim)
        .take_while(|line| line.is_empty() || line.starts_with(marker))
        .filter_map(|line| line.strip_prefix(marker));
    for line in header {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match key.trim().to_ascii_lowercase().as_str() {
            "title" => title = Some(value),
            "engine" if Kind::parse(value) != Some(engine) => return None,
            "needs" => needs = Some(value),
            "delta-key" => delta_key = Some(value),
            _ => {}
        }
    }
    Some(Diagnostic {
        title: title.unwrap_or(name).to_owned(),
        engine,
        needs: needs.map(str::to_owned),
        delta_key: delta_key.map(str::to_owned),
        text: text.to_owned(),
    })
}

/// The scripts of `engine`: the bundled ones, then the user's in `<user_dir>/<engine>/`, read from
/// disk on every call so a file dropped there is listed without a restart. A file that cannot be
/// read, whose header names another engine, or whose title is already listed, is left out.
pub fn load(engine: Kind, user_dir: Option<&Path>) -> Vec<Diagnostic> {
    let mut found: Vec<Diagnostic> = BUNDLED
        .iter()
        .filter(|(kind, _, _)| *kind == engine)
        .filter_map(|(_, name, text)| parse(text, name, engine))
        .collect();
    if let Some(dir) = user_dir {
        for script in user_scripts(&dir.join(engine.label()), engine) {
            if !found.iter().any(|listed| listed.title == script.title) {
                found.push(script);
            }
        }
    }
    found
}

/// `<data dir>/diagnostics`, the directory the user drops scripts in; None when the system has no
/// data directory.
pub fn user_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("", "", "osprey").map(|dirs| dirs.data_dir().join("diagnostics"))
}

/// What a failed run of a script needing `needs` says: `needs <needs>` in front of a server
/// refusal for lack of permission, the message itself otherwise.
pub fn explain_failure(message: &str, needs: Option<&str>) -> String {
    match needs {
        Some(needs) if is_permission_error(message) => format!("needs {needs}: {message}"),
        _ => message.to_owned(),
    }
}

/// Whether `message` carries one of the [`PERMISSION_CODES`].
fn is_permission_error(message: &str) -> bool {
    PERMISSION_CODES.iter().any(|code| message.contains(code))
}

/// What starts a header line in a script of `engine`.
fn comment_marker(engine: Kind) -> &'static str {
    match engine {
        Kind::Mssql => "--",
        Kind::Redis | Kind::Elastic | Kind::Pulsar => "#",
    }
}

/// The extension of a script file of `engine`.
fn extension(engine: Kind) -> &'static str {
    match engine {
        Kind::Mssql => "sql",
        Kind::Redis => "redis",
        Kind::Elastic => "es",
        Kind::Pulsar => "pulsar",
    }
}

/// The readable scripts of `engine` in `dir`, by file name; none when the directory is missing.
fn user_scripts(dir: &Path, engine: Kind) -> Vec<Diagnostic> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case(extension(engine)))
        })
        .collect();
    paths.sort();
    paths
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).ok()?;
            let name = path.file_stem()?.to_string_lossy();
            parse(&text, &name, engine)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUNDLED_TITLES: [&str; 14] = [
        "Activity",
        "Blocking",
        "Index usage",
        "Locks",
        "Missing indexes",
        "Open transactions",
        "Waits",
        "Top queries by CPU",
        "Top queries by reads",
        "Database properties",
        "Query Store top consumers",
        "Query Store regressed queries",
        "Agent jobs",
        "Deadlocks",
    ];

    // every bundled script has to pass the read-only gate, or a diagnostic on a read-only profile
    // asks for the override and the DBA's one-keystroke view becomes a question.
    #[test]
    fn every_bundled_script_passes_the_read_only_gate() {
        for (engine, name, text) in BUNDLED {
            let script = parse(text, name, *engine).expect("a script of its own engine");
            assert_eq!(engine.check_read_only(&script.text), Ok(()), "{name}");
        }
    }

    // the compare feature keys on the header of the bundled waits script: dropping its delta-key
    // line leaves `Compare with previous run` without a key and nothing fails.
    #[test]
    fn the_bundled_waits_script_diffs_by_wait_type() {
        let waits = load(Kind::Mssql, None)
            .into_iter()
            .find(|script| script.title == "Waits")
            .expect("a bundled Waits script");
        assert_eq!(waits.delta_key.as_deref(), Some("wait_type"));
    }

    // the compare feature keys on the header of the two top-queries scripts: dropping their
    // delta-key leaves `Compare with previous run` without a key and nothing fails.
    #[test]
    fn the_bundled_top_queries_scripts_diff_by_query_hash() {
        for title in ["Top queries by CPU", "Top queries by reads"] {
            let script = load(Kind::Mssql, None)
                .into_iter()
                .find(|script| script.title == title)
                .expect("a bundled top queries script");
            assert_eq!(script.delta_key.as_deref(), Some("query_hash"), "{title}");
        }
    }

    // a Redis or Elasticsearch tab must not list the T-SQL scripts (nor the reverse): their `--`
    // header is no `#` header, so without the bundled engine they pass as scripts of any engine.
    #[test]
    fn the_bundled_scripts_are_listed_for_their_own_engine_only() {
        assert_eq!(load(Kind::Mssql, None).len(), 14);
        let redis = load(Kind::Redis, None);
        let titles: Vec<&str> = redis.iter().map(|d| d.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Slow log", "Clients", "Command stats", "Configuration"]
        );
        assert_eq!(redis[2].delta_key.as_deref(), Some("command"));
        let elastic = load(Kind::Elastic, None);
        let titles: Vec<&str> = elastic.iter().map(|d| d.title.as_str()).collect();
        assert_eq!(titles, ["Shards", "Allocation explain", "Indices", "Nodes"]);
    }

    // the card names what each script shows; an edited path, `h=` column or lost `format=json` would
    // leave the titles intact and the grid without state, settings, heap or disk.
    #[test]
    fn the_elasticsearch_scripts_request_what_the_card_names() {
        let requests: Vec<Vec<String>> = load(Kind::Elastic, None)
            .iter()
            .map(|d| {
                crate::es::console::parse_console(&d.text)
                    .expect("a console script")
                    .into_iter()
                    .map(|r| r.path)
                    .collect()
            })
            .collect();
        let [shards, explain, indices, nodes] = &requests[..] else {
            panic!("four scripts: {requests:?}");
        };
        assert!(shards[0].starts_with("/_cat/shards?format=json") && shards[0].contains("state"));
        assert_eq!(explain, &["/_cluster/allocation/explain"]);
        assert!(indices[0].starts_with("/_cat/indices?format=json"));
        for column in ["pri", "rep", "docs.count", "store.size"] {
            assert!(indices[0].contains(column), "{column}");
        }
        for setting in ["number_of_shards", "number_of_replicas", "refresh_interval"] {
            assert!(indices[1].starts_with("/_all/_settings/") && indices[1].contains(setting));
        }
        assert!(nodes[0].starts_with("/_cat/nodes?format=json"));
        for column in ["heap.percent", "disk.used_percent"] {
            assert!(nodes[0].contains(column), "{column}");
        }
    }

    // a user script without a header still needs a name in the palette: an empty title gives a row
    // reading `Diagnostics: ` that nobody can tell apart.
    #[test]
    fn a_script_without_a_title_is_listed_under_its_file_name() {
        let script = parse("SELECT 1;\n", "locks", Kind::Mssql).expect("a script");
        assert_eq!(script.title, "locks");
    }

    // the header has to be read field by field: a parser that stops at the first line loses the
    // `needs` the permission error names and the `delta-key` the compare works from.
    #[test]
    fn the_header_gives_title_engine_needs_and_delta_key() {
        let text = "-- title: Wait stats\n-- engine: mssql\n-- needs: VIEW SERVER STATE\n\
                    -- delta-key: wait_type\nSELECT 1 AS [needs: x];\n-- title: not this";
        assert_eq!(
            parse(text, "waits", Kind::Mssql),
            Some(Diagnostic {
                title: "Wait stats".to_owned(),
                engine: Kind::Mssql,
                needs: Some("VIEW SERVER STATE".to_owned()),
                delta_key: Some("wait_type".to_owned()),
                text: text.to_owned(),
            })
        );
    }

    // a Redis script's header is `#` lines: reading `--` there finds no title and lists the file
    // under its name.
    #[test]
    fn a_redis_header_uses_hash_comments() {
        let script = parse(
            "# title: Slow log\nSLOWLOG GET 10\n",
            "slowlog",
            Kind::Redis,
        )
        .expect("a redis script");
        assert_eq!(script.title, "Slow log");
    }

    // a script whose header names another engine must stay out of this engine's palette: run there
    // it is a script in the wrong language.
    #[test]
    fn a_header_naming_another_engine_is_left_out() {
        assert_eq!(parse("-- engine: redis\nINFO\n", "info", Kind::Mssql), None);
    }

    // the user's file is read on every load: a list read once at startup only shows a dropped
    // script after a restart.
    #[test]
    fn a_user_script_dropped_between_two_loads_is_listed_by_the_second() {
        let scratch = Scratch::new("reload");
        assert_eq!(titles(load(Kind::Mssql, Some(&scratch.0))), BUNDLED_TITLES);

        scratch.write("mine.sql", "-- title: Mine\nSELECT 1;\n");
        scratch.write("notes.txt", "-- title: Notes\n");
        assert_eq!(
            titles(load(Kind::Mssql, Some(&scratch.0))),
            [&BUNDLED_TITLES[..], &["Mine"]].concat()
        );
    }

    // a user script titled like a listed one would give two rows of one title, and choosing either
    // opens the first: the second row is a lie.
    #[test]
    fn a_user_script_titled_like_a_listed_one_is_left_out() {
        let scratch = Scratch::new("duplicate");
        scratch.write("mine.sql", "-- title: Activity\nSELECT 1;\n");
        assert_eq!(titles(load(Kind::Mssql, Some(&scratch.0))), BUNDLED_TITLES);
        assert_ne!(
            load(Kind::Mssql, Some(&scratch.0))[0].text,
            "-- title: Activity\nSELECT 1;\n"
        );
    }

    // only a refusal for lack of permission names the permission: on a syntax error "needs VIEW
    // SERVER STATE" sends the user to the DBA for nothing.
    #[test]
    fn only_a_permission_error_names_what_the_script_needs() {
        for code in [297, 300, 229] {
            let denied = format!(
                "Token error: 'The permission was denied.' on server example.test executing  on \
                 line 1 (code: {code}, state: 1, class: 14)"
            );
            assert_eq!(
                explain_failure(&denied, Some("VIEW SERVER STATE")),
                format!("needs VIEW SERVER STATE: {denied}"),
                "{code}"
            );
        }
        let denied = "Token error: 'denied' on server example.test executing  on line 1 (code: \
                      300, state: 1, class: 14)";
        let syntax = "Token error: 'Incorrect syntax near 'x'.' on server example.test executing  \
                      on line 1 (code: 102, state: 1, class: 15)";
        assert_eq!(explain_failure(syntax, Some("VIEW SERVER STATE")), syntax);
        assert_eq!(explain_failure(denied, None), denied);
    }

    /// The titles of `found`, in order.
    fn titles(found: Vec<Diagnostic>) -> Vec<String> {
        found.into_iter().map(|script| script.title).collect()
    }

    /// A scratch user directory with an empty `mssql/` in it, removed when dropped, also when a
    /// test fails.
    struct Scratch(PathBuf);

    impl Scratch {
        /// A fresh scratch directory named after `test`.
        fn new(test: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("osprey-diag-{test}-{}", std::process::id()));
            std::fs::create_dir_all(root.join("mssql")).expect("a scratch dir");
            Self(root)
        }

        /// Writes `text` to `mssql/<name>`.
        fn write(&self, name: &str, text: &str) {
            std::fs::write(self.0.join("mssql").join(name), text).expect("a scratch file");
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
