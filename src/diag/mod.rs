//! The diagnostic library: named read-only scripts, bundled with the app or dropped by the user in
//! `<data dir>/diagnostics/<engine>/`, described by a header of comment lines.

use std::path::{Path, PathBuf};

use crate::engine::Kind;

/// The scripts compiled into the app: file name and text.
const BUNDLED: &[(&str, &str)] = &[
    (
        "activity",
        include_str!("../../diagnostics/mssql/activity.sql"),
    ),
    (
        "blocking",
        include_str!("../../diagnostics/mssql/blocking.sql"),
    ),
];

/// The SQL Server errors that say the login lacks a permission: 297 (no permission for the action),
/// 300 (a permission was denied on an object), 229 (a permission was denied on an object of a schema).
const PERMISSION_CODES: &[u32] = &[297, 300, 229];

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
    let mut diagnostic = Diagnostic {
        title: name.to_owned(),
        engine,
        needs: None,
        delta_key: None,
        text: text.to_owned(),
    };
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
            "title" => diagnostic.title = value.to_owned(),
            "engine" if Kind::parse(value) != Some(engine) => return None,
            "needs" => diagnostic.needs = Some(value.to_owned()),
            "delta-key" => diagnostic.delta_key = Some(value.to_owned()),
            _ => {}
        }
    }
    Some(diagnostic)
}

/// The scripts of `engine`: the bundled ones, then the user's in `<user_dir>/<engine>/`, read from
/// disk on every call so a file dropped there is listed without a restart. A file that cannot be
/// read, or whose header names another engine, is left out.
pub fn load(engine: Kind, user_dir: Option<&Path>) -> Vec<Diagnostic> {
    let mut found: Vec<Diagnostic> = BUNDLED
        .iter()
        .filter_map(|(name, text)| parse(text, name, engine))
        .collect();
    if let Some(dir) = user_dir {
        found.extend(user_scripts(&dir.join(engine.label()), engine));
    }
    found
}

/// `<data dir>/diagnostics`, the directory the user drops scripts in; None when the system has no
/// data directory.
pub fn user_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("", "", "mssql-ui")
        .map(|dirs| dirs.data_dir().join("diagnostics"))
}

/// What a failed run of a script needing `needs` says: `needs <needs>` in front of a server
/// refusal for lack of permission, the message itself otherwise.
pub fn explain_failure(message: &str, needs: Option<&str>) -> String {
    match needs {
        Some(needs) if is_permission_error(message) => format!("needs {needs}: {message}"),
        _ => message.to_owned(),
    }
}

/// Whether `message` carries one of the [`PERMISSION_CODES`], as the driver writes a server error:
/// `… (code: 300, state: …`.
fn is_permission_error(message: &str) -> bool {
    PERMISSION_CODES
        .iter()
        .any(|code| message.contains(&format!("(code: {code},")))
}

/// What starts a header line in a script of `engine`.
fn comment_marker(engine: Kind) -> &'static str {
    match engine {
        Kind::Mssql => "--",
        Kind::Redis | Kind::Elastic => "#",
    }
}

/// The extension of a script file of `engine`.
fn extension(engine: Kind) -> &'static str {
    match engine {
        Kind::Mssql => "sql",
        Kind::Redis => "redis",
        Kind::Elastic => "es",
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

    // every bundled script has to pass the read-only gate, or a diagnostic on a read-only profile
    // asks for the override and the DBA's one-keystroke view becomes a question.
    #[test]
    fn every_bundled_script_passes_the_read_only_gate() {
        for (name, text) in BUNDLED {
            let script = parse(text, name, Kind::Mssql).expect("a bundled mssql script");
            assert_eq!(
                script.engine.check_read_only(&script.text),
                Ok(()),
                "{name}"
            );
        }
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
        let root = std::env::temp_dir().join(format!("mssql-ui-diag-{}", std::process::id()));
        let dir = root.join("mssql");
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        let titles = |found: Vec<Diagnostic>| -> Vec<String> {
            found.into_iter().map(|script| script.title).collect()
        };
        assert_eq!(
            titles(load(Kind::Mssql, Some(&root))),
            ["Activity", "Blocking"]
        );

        std::fs::write(dir.join("locks.sql"), "-- title: Locks\nSELECT 1;\n").expect("a script");
        std::fs::write(dir.join("notes.txt"), "-- title: Notes\n").expect("a note");
        let found = titles(load(Kind::Mssql, Some(&root)));
        std::fs::remove_dir_all(&root).expect("the scratch dir removed");
        assert_eq!(found, ["Activity", "Blocking", "Locks"]);
    }

    // only a refusal for lack of permission names the permission: on a syntax error "needs VIEW
    // SERVER STATE" sends the user to the DBA for nothing.
    #[test]
    fn only_a_permission_error_names_what_the_script_needs() {
        let denied = "Token error: 'VIEW SERVER STATE permission was denied on object 'server', \
                      database 'master'.' on server example.test executing  on line 1 (code: 300, \
                      state: 1, class: 14)";
        assert_eq!(
            explain_failure(denied, Some("VIEW SERVER STATE")),
            format!("needs VIEW SERVER STATE: {denied}")
        );
        let syntax = "Token error: 'Incorrect syntax near 'x'.' on server example.test executing  \
                      on line 1 (code: 102, state: 1, class: 15)";
        assert_eq!(explain_failure(syntax, Some("VIEW SERVER STATE")), syntax);
        assert_eq!(explain_failure(denied, None), denied);
    }
}
