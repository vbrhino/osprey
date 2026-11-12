//! The read-only gate: a script passes only when every statement of every `GO` batch only reads.

use crate::sql::batch::split_batches;
use crate::sql::lex::{Token, TokenKind, tokenize};

/// A script the read-only gate will not send.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("read-only connection: {0}")]
pub struct Refused(pub String);

/// The procs `EXEC`/`EXECUTE` may name, with or without the `sys.` prefix.
const INFO_PROCS: &[&str] = &[
    "sp_columns",
    "sp_databases",
    "sp_depends",
    "sp_fkeys",
    "sp_help",
    "sp_helpconstraint",
    "sp_helpdb",
    "sp_helpindex",
    "sp_helptext",
    "sp_pkeys",
    "sp_server_info",
    "sp_statistics",
    "sp_stored_procedures",
    "sp_tables",
    "sp_who",
    "sp_who2",
];

/// Words that write, take locks, or change server or session state wherever they appear.
const DENIED_WORDS: &[&str] = &[
    "ADD",
    "ALTER",
    "BACKUP",
    "BEGIN",
    "BULK",
    "CHECKPOINT",
    "COMMIT",
    "CONVERSATION",
    "CREATE",
    "DBCC",
    "DELETE",
    "DENY",
    "DISABLE",
    "DROP",
    "ENABLE",
    "GOTO",
    "GRANT",
    "HOLDLOCK",
    "INSERT",
    "INTO",
    "KILL",
    "MERGE",
    "OPEN",
    "OPENDATASOURCE",
    "OPENQUERY",
    "OPENROWSET",
    "PAGLOCK",
    "QUERYTRACEON",
    "RAISERROR",
    "READCOMMITTEDLOCK",
    "RECEIVE",
    "RECONFIGURE",
    "REPEATABLEREAD",
    "RESTORE",
    "REVERT",
    "REVOKE",
    "ROLLBACK",
    "SAVE",
    "SEND",
    "SERIALIZABLE",
    "SETUSER",
    "SHUTDOWN",
    "SP_EXECUTESQL",
    "TABLOCK",
    "TABLOCKX",
    "THROW",
    "TRUNCATE",
    "UPDATE",
    "UPDATETEXT",
    "UPDLOCK",
    "WAITFOR",
    "WHILE",
    "WRITETEXT",
    "XLOCK",
];

/// The session options a `SET` may change; `SET TRANSACTION` is judged by `check_isolation`.
const SET_OPTIONS: &[&str] = &[
    "NOCOUNT",
    "STATISTICS",
    "SHOWPLAN_XML",
    "SHOWPLAN_TEXT",
    "SHOWPLAN_ALL",
    "ROWCOUNT",
    "LANGUAGE",
    "DATEFORMAT",
    "DATEFIRST",
    "ARITHABORT",
    "ANSI_NULLS",
    "ANSI_WARNINGS",
    "ANSI_PADDING",
    "QUOTED_IDENTIFIER",
    "CONCAT_NULL_YIELDS_NULL",
    "LOCK_TIMEOUT",
    "XACT_ABORT",
    "TEXTSIZE",
];

/// The words that may start a statement; `(` starts a parenthesised `SELECT`.
const STATEMENT_STARTS: &[&str] = &[
    "SELECT", "WITH", "DECLARE", "SET", "PRINT", "USE", "EXEC", "EXECUTE",
];

const NOT_A_STATEMENT_START: &str =
    "only SELECT, WITH, DECLARE, SET, PRINT, USE and info procs may start a statement";

/// Ok when every statement of every GO batch of `script` only reads; anything unrecognised is refused.
pub fn check_read_only(script: &str) -> Result<(), Refused> {
    let batches = split_batches(script);
    if batches.is_empty() {
        return Err(Refused("empty script".to_owned()));
    }
    for batch in &batches {
        let tokens = tokenize(batch).map_err(|error| Refused(error.to_string()))?;
        if tokens
            .iter()
            .all(|token| token.kind == TokenKind::Semicolon)
        {
            return Err(Refused("empty script".to_owned()));
        }
        check_batch(&tokens)?;
    }
    Ok(())
}

/// The keywords whose own token is not enough to judge them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Keyword {
    Next,
    Exec,
    Set,
}

/// The keyword at `text` when the gate has to look at what follows it.
fn keyword(text: &str) -> Option<Keyword> {
    if text.eq_ignore_ascii_case("NEXT") {
        return Some(Keyword::Next);
    }
    if text.eq_ignore_ascii_case("EXEC") || text.eq_ignore_ascii_case("EXECUTE") {
        return Some(Keyword::Exec);
    }
    if text.eq_ignore_ascii_case("SET") {
        return Some(Keyword::Set);
    }
    None
}

/// Walks one batch: every token is judged on its own, and `;` only says where a statement may start.
fn check_batch(tokens: &[Token<'_>]) -> Result<(), Refused> {
    let mut at_start = true;
    for (index, token) in tokens.iter().enumerate() {
        if token.kind == TokenKind::Semicolon {
            at_start = true;
            continue;
        }
        if token.kind == TokenKind::Word && is_denied(token.text) {
            return Err(not_allowed(token.text));
        }
        if at_start {
            at_start = false;
            if !starts_statement(token) {
                return Err(Refused(NOT_A_STATEMENT_START.to_owned()));
            }
        }
        if token.kind != TokenKind::Word {
            continue;
        }
        match keyword(token.text) {
            Some(Keyword::Next) if is_word(tokens, index + 1, "VALUE") => {
                return Err(not_allowed(token.text));
            }
            Some(Keyword::Exec) => check_proc(tokens, token.text, index + 1)?,
            Some(Keyword::Set) => check_set(tokens, token.text, index + 1)?,
            _ => {}
        }
    }
    Ok(())
}

/// A denied word, or an extended proc, writes or escalates wherever it stands.
fn is_denied(text: &str) -> bool {
    DENIED_WORDS
        .iter()
        .any(|word| text.eq_ignore_ascii_case(word))
        || text
            .get(..3)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("xp_"))
}

/// The only shapes a statement may take: a listed keyword or a parenthesised select.
fn starts_statement(token: &Token<'_>) -> bool {
    match token.kind {
        TokenKind::Word => STATEMENT_STARTS
            .iter()
            .any(|start| token.text.eq_ignore_ascii_case(start)),
        TokenKind::Punct => token.text == "(",
        _ => false,
    }
}

/// `EXEC`/`EXECUTE` must name an info proc, optionally qualified by `sys.` and by nothing more.
fn check_proc(tokens: &[Token<'_>], exec: &str, operand: usize) -> Result<(), Refused> {
    let proc = if is_word(tokens, operand, "sys") && is_punct(tokens, operand + 1, ".") {
        operand + 2
    } else {
        operand
    };
    match tokens.get(proc) {
        Some(token)
            if token.kind == TokenKind::Word
                && INFO_PROCS
                    .iter()
                    .any(|name| token.text.eq_ignore_ascii_case(name)) =>
        {
            if is_punct(tokens, proc + 1, ".") {
                return Err(refuse_at(tokens, proc + 1, token.text));
            }
            Ok(())
        }
        Some(token) => Err(not_allowed(token.text)),
        None => Err(not_allowed(exec)),
    }
}

/// `SET` may assign a variable or change a listed session option, nothing else.
fn check_set(tokens: &[Token<'_>], set: &str, operand: usize) -> Result<(), Refused> {
    let Some(token) = tokens.get(operand) else {
        return Err(not_allowed(set));
    };
    if token.kind == TokenKind::Variable {
        return Ok(());
    }
    if token.kind != TokenKind::Word {
        return Err(not_allowed(token.text));
    }
    if token.text.eq_ignore_ascii_case("TRANSACTION") {
        return check_isolation(tokens, operand + 1, token.text);
    }
    if SET_OPTIONS
        .iter()
        .any(|option| token.text.eq_ignore_ascii_case(option))
    {
        return Ok(());
    }
    Err(not_allowed(token.text))
}

/// `SET TRANSACTION` only sets an isolation level, and only one that does not hold locks: the
/// backstop transaction of a read-only connection would otherwise block writers.
fn check_isolation<'a>(
    tokens: &[Token<'a>],
    mut at: usize,
    mut previous: &'a str,
) -> Result<(), Refused> {
    for expected in ["ISOLATION", "LEVEL"] {
        if !is_word(tokens, at, expected) {
            return Err(refuse_at(tokens, at, previous));
        }
        previous = tokens[at].text;
        at += 1;
    }
    if is_word(tokens, at, "SNAPSHOT") {
        return Ok(());
    }
    if is_word(tokens, at, "READ") {
        previous = tokens[at].text;
        at += 1;
        if is_word(tokens, at, "UNCOMMITTED") || is_word(tokens, at, "COMMITTED") {
            return Ok(());
        }
    }
    Err(refuse_at(tokens, at, previous))
}

fn is_word(tokens: &[Token<'_>], at: usize, text: &str) -> bool {
    tokens
        .get(at)
        .is_some_and(|token| token.kind == TokenKind::Word && token.text.eq_ignore_ascii_case(text))
}

fn is_punct(tokens: &[Token<'_>], at: usize, text: &str) -> bool {
    tokens
        .get(at)
        .is_some_and(|token| token.kind == TokenKind::Punct && token.text == text)
}

/// Names the token at `at`, or `previous` when the script ends there.
fn refuse_at(tokens: &[Token<'_>], at: usize, previous: &str) -> Refused {
    not_allowed(tokens.get(at).map_or(previous, |token| token.text))
}

fn not_allowed(text: &str) -> Refused {
    Refused(format!("{text} is not allowed"))
}

#[cfg(test)]
mod tests {
    use super::check_read_only;

    // The whole point of the gate: every read shape the app sends stays allowed.
    #[test]
    fn read_only_scripts_pass() {
        for script in [
            "SELECT 1",
            "select 1 from T where n > 2",
            "WITH c AS (SELECT 1 AS n) SELECT n FROM c",
            "(SELECT 1)",
            "DECLARE @v int; SET @v = (SELECT 1); PRINT @v",
            "SET NOCOUNT ON",
            "SET STATISTICS IO ON",
            "SET SHOWPLAN_XML ON",
            "SET TRANSACTION ISOLATION LEVEL READ UNCOMMITTED",
            "SET TRANSACTION ISOLATION LEVEL READ COMMITTED",
            "SET TRANSACTION ISOLATION LEVEL SNAPSHOT",
            "PRINT 'x'",
            "USE x",
            "EXEC sp_help 'dbo.t'",
            "EXECUTE sys.sp_helptext 'v'",
            "exec sp_who2",
            "execute sys.sp_helpdb",
            "set nocount on",
            "SELECT n FROM t ORDER BY n OFFSET 0 ROWS FETCH NEXT 5 ROWS ONLY",
            "SELECT 1; SELECT 2;",
            "SELECT 1\nSELECT 2",
            "SELECT 1\nGO\nSELECT 2",
        ] {
            assert!(check_read_only(script).is_ok(), "{script}");
        }
    }

    // A keyword hidden in a string, comment or quoted name is not a keyword.
    #[test]
    fn keywords_in_strings_comments_and_quoted_names_are_ignored() {
        for script in [
            "SELECT 'DELETE' AS [drop] -- update",
            "SELECT N'INSERT' AS \"UPDATE\" /* MERGE */ FROM t",
        ] {
            assert!(check_read_only(script).is_ok(), "{script}");
        }
    }

    // A DML word missing from the deny list: mid-batch nothing refuses it, at batch start the
    // statement-start reason would name no word at all.
    #[test]
    fn write_statements_are_refused() {
        for (script, word) in [
            ("INSERT INTO t VALUES (1)", "INSERT"),
            ("UPDATE t SET n = 1", "UPDATE"),
            ("DELETE FROM t", "DELETE"),
            (
                "MERGE INTO t USING s ON 1 = 1 WHEN MATCHED THEN DELETE",
                "MERGE",
            ),
            ("TRUNCATE TABLE t", "TRUNCATE"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // A DDL word missing from the deny list would let the statement through unrefused.
    #[test]
    fn ddl_is_refused() {
        for (script, word) in [
            ("CREATE TABLE t (n int)", "CREATE"),
            ("ALTER TABLE t ADD c int", "ALTER"),
            ("DROP TABLE t", "DROP"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Rights are state: GRANT/REVOKE/DENY never reach the server.
    #[test]
    fn rights_changes_are_refused() {
        for word in ["GRANT", "REVOKE", "DENY"] {
            let script = format!("{word} SELECT ON t TO u");
            assert_eq!(
                refusal(&script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // `SELECT … INTO` looks like a read but creates a table.
    #[test]
    fn select_into_is_refused() {
        assert_eq!(
            refusal("SELECT n INTO t FROM u"),
            "read-only connection: INTO is not allowed"
        );
    }

    // A CTE does not make the statement that follows it a read.
    #[test]
    fn cte_then_delete_is_refused() {
        assert_eq!(
            refusal("WITH x AS (SELECT 1 AS n) DELETE FROM x"),
            "read-only connection: DELETE is not allowed"
        );
    }

    // `;` exposes a write as a statement start, even after an allowed one.
    #[test]
    fn write_after_semicolon_is_refused() {
        assert_eq!(
            refusal("SELECT 1; DROP TABLE t"),
            "read-only connection: DROP is not allowed"
        );
    }

    // T-SQL needs no `;` between statements, so a second statement on the next line or the same one
    // must not slip through.
    #[test]
    fn write_without_semicolon_is_refused() {
        for script in ["SELECT 1\nDROP TABLE t", "SELECT 1 DROP TABLE t"] {
            assert_eq!(refusal(script), "read-only connection: DROP is not allowed");
        }
    }

    // Every GO batch is gated, not only the first.
    #[test]
    fn write_after_go_is_refused() {
        assert_eq!(
            refusal("SELECT 1\nGO\nDELETE FROM t"),
            "read-only connection: DELETE is not allowed"
        );
    }

    // A case-sensitive deny list lets `SELECT 1` newline `delete from t` through.
    #[test]
    fn denied_words_are_refused_whatever_their_case() {
        for (script, word) in [
            ("SELECT 1\ndelete from t", "delete"),
            ("SELECT * FROM t WITH (updlock)", "updlock"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // `EXEC` only runs a named info proc: no string, no variable, no alias, no other name, and no
    // three-part name that hides behind `sys.`.
    #[test]
    fn exec_must_name_an_allowed_info_proc() {
        for (script, token) in [
            ("EXEC sp_weird", "sp_weird"),
            ("EXEC('DELETE FROM t')", "("),
            ("EXEC @p", "@p"),
            ("EXECUTE AS LOGIN = 'x'", "AS"),
            ("EXEC sp_executesql N'SELECT 1'", "sp_executesql"),
            ("EXEC xp_cmdshell 'dir'", "xp_cmdshell"),
            ("EXEC master..xp_cmdshell 'dir'", "master"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {token} is not allowed")
            );
        }
    }

    // The deny list also catches those two names where the EXEC operand check does not look.
    #[test]
    fn dynamic_sql_and_extended_procs_are_denied_words() {
        for (script, word) in [
            ("EXEC sp_help xp_cmdshell", "xp_cmdshell"),
            ("EXEC sp_help sp_executesql", "sp_executesql"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Transactions are refused: the gate does not know what the rollback backstop would undo.
    #[test]
    fn transactions_are_refused() {
        for (script, word) in [
            ("BEGIN TRAN", "BEGIN"),
            ("COMMIT", "COMMIT"),
            ("ROLLBACK", "ROLLBACK"),
            ("SAVE TRAN s", "SAVE"),
            ("BEGIN SELECT 1 END", "BEGIN"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // A linked-server call can write on another server.
    #[test]
    fn linked_server_queries_are_refused() {
        for word in ["OPENQUERY", "OPENROWSET", "OPENDATASOURCE"] {
            let script = format!("SELECT * FROM {word}(s, 'x')");
            assert_eq!(
                refusal(&script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // A sequence consumes a value, which is a write; FETCH NEXT is not that.
    #[test]
    fn sequence_values_are_refused() {
        assert_eq!(
            refusal("SELECT NEXT VALUE FOR s"),
            "read-only connection: NEXT is not allowed"
        );
    }

    // Server-wide commands need their own words on the deny list.
    #[test]
    fn server_state_commands_are_refused() {
        for (script, word) in [
            ("DBCC CHECKIDENT('t')", "DBCC"),
            ("BACKUP DATABASE x TO DISK = 'y'", "BACKUP"),
            ("RESTORE DATABASE x FROM DISK = 'y'", "RESTORE"),
            ("KILL 52", "KILL"),
            ("SHUTDOWN", "SHUTDOWN"),
            ("RECONFIGURE", "RECONFIGURE"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Bulk loads and text writes start with words that are not DML.
    #[test]
    fn bulk_and_text_writes_are_refused() {
        for (script, word) in [
            ("BULK INSERT t FROM 'f'", "BULK"),
            ("WRITETEXT t.c 0x1 'x'", "WRITETEXT"),
            ("UPDATETEXT t.c 0x1 0 'x'", "UPDATETEXT"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Service Broker and trigger commands mid-batch, without `;` to mark them.
    #[test]
    fn broker_and_trigger_commands_mid_batch_are_refused() {
        for (script, word) in [
            ("SELECT 1\nDISABLE TRIGGER trg ON t", "DISABLE"),
            ("SELECT 1\nENABLE TRIGGER trg ON t", "ENABLE"),
            ("SELECT 1\nRECEIVE * FROM q", "RECEIVE"),
            ("SELECT 1\nSEND ON CONVERSATION @h MESSAGE TYPE x", "SEND"),
            ("SELECT 1\nEND CONVERSATION @h", "CONVERSATION"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // CHECKPOINT and SETUSER change server and session state mid-batch.
    #[test]
    fn checkpoint_and_setuser_mid_batch_are_refused() {
        for (script, word) in [
            ("SELECT 1\nCHECKPOINT", "CHECKPOINT"),
            ("SELECT 1\nSETUSER 'u'", "SETUSER"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Table hints take locks the read-only session would hold in its backstop transaction.
    #[test]
    fn lock_hints_are_refused() {
        for hint in [
            "UPDLOCK",
            "XLOCK",
            "HOLDLOCK",
            "TABLOCK",
            "TABLOCKX",
            "PAGLOCK",
            "SERIALIZABLE",
        ] {
            let script = format!("SELECT * FROM t WITH ({hint})");
            assert_eq!(
                refusal(&script),
                format!("read-only connection: {hint} is not allowed")
            );
        }
    }

    // An isolation level other than the three that do not hold locks is refused by name.
    #[test]
    fn isolation_level_is_limited() {
        for (script, word) in [
            (
                "SET TRANSACTION ISOLATION LEVEL SERIALIZABLE",
                "SERIALIZABLE",
            ),
            (
                "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ",
                "REPEATABLE",
            ),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // An isolation clause that stops halfway or says something else sets nothing: refused.
    #[test]
    fn isolation_clause_must_be_complete() {
        for (script, word) in [
            ("SET TRANSACTION ISOLATION LEVEL READ", "READ"),
            ("SET TRANSACTION ISOLATION LEVEL", "LEVEL"),
            ("SET TRANSACTION foo", "foo"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // `SET` of anything outside the session options — IDENTITY_INSERT above all — is refused.
    #[test]
    fn set_options_outside_the_list_are_refused() {
        for (script, word) in [
            ("SET IDENTITY_INSERT t ON", "IDENTITY_INSERT"),
            ("SET ANSI_DEFAULTS ON", "ANSI_DEFAULTS"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Loops, waits, jumps, errors, cursors and signatures block the server or reach beyond a read.
    #[test]
    fn control_flow_and_server_escapes_are_refused() {
        for (script, word) in [
            ("SELECT 1 WAITFOR DELAY '00:00:01'", "WAITFOR"),
            ("SELECT 1 WHILE 1 = 1 SELECT 1", "WHILE"),
            ("SELECT 1 GOTO l", "GOTO"),
            ("SELECT 1 RAISERROR('x', 10, 1) WITH LOG", "RAISERROR"),
            ("SELECT 1 THROW 50000, 'x', 1", "THROW"),
            ("SELECT 1 ADD SIGNATURE TO p BY CERTIFICATE c", "ADD"),
            ("SELECT 1 OPEN c", "OPEN"),
            ("SELECT 1 REVERT", "REVERT"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // Hints that hold locks or switch server trace flags are not reads.
    #[test]
    fn locking_and_trace_hints_are_refused() {
        for (script, word) in [
            ("SELECT * FROM t WITH (REPEATABLEREAD)", "REPEATABLEREAD"),
            (
                "SELECT * FROM t WITH (READCOMMITTEDLOCK)",
                "READCOMMITTEDLOCK",
            ),
            ("SELECT 1 OPTION (QUERYTRACEON 9481)", "QUERYTRACEON"),
        ] {
            assert_eq!(
                refusal(script),
                format!("read-only connection: {word} is not allowed")
            );
        }
    }

    // A dotted name after an info proc runs another proc: the proc name must end there.
    #[test]
    fn exec_with_a_dotted_proc_name_is_refused() {
        for script in [
            "EXEC sp_help.evil_proc",
            "EXEC sp_tables.dbo.evil",
            "EXEC sys.sp_help.evil_proc",
        ] {
            assert_eq!(refusal(script), "read-only connection: . is not allowed");
        }
    }

    // A higher deadlock priority changes how the server picks victims for everyone.
    #[test]
    fn deadlock_priority_is_refused() {
        assert_eq!(
            refusal("SET DEADLOCK_PRIORITY HIGH"),
            "read-only connection: DEADLOCK_PRIORITY is not allowed"
        );
    }

    // A start the gate does not know is refused at a batch start, after `;` and in a later GO batch.
    #[test]
    fn unknown_statement_starts_are_refused() {
        for script in [
            "IF 1 = 1 SELECT 1",
            "SELECT 1; RETURN",
            "SELECT 1\nGO\nRETURN",
        ] {
            assert_eq!(
                refusal(script),
                "read-only connection: only SELECT, WITH, DECLARE, SET, PRINT, USE and info procs \
                 may start a statement"
            );
        }
    }

    // A script, or a batch of one, with nothing in it but comments, whitespace or `;` is a script the
    // gate judged nothing in: refused.
    #[test]
    fn empty_script_is_refused() {
        for script in [
            "",
            "   \n  \n",
            "\nGO\n",
            "-- only a comment",
            "/* x */",
            ";",
            ";;",
            "SELECT 1\nGO\n-- done",
        ] {
            assert_eq!(refusal(script), "read-only connection: empty script");
        }
    }

    // A construct that never ends cannot be judged, so it is refused with the lexer's reason.
    #[test]
    fn lex_error_is_refused() {
        assert_eq!(
            refusal("SELECT 'abc"),
            "read-only connection: unterminated string"
        );
    }

    fn refusal(script: &str) -> String {
        check_read_only(script)
            .expect_err("the gate must refuse this script")
            .to_string()
    }
}
