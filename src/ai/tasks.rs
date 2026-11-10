//! The prompt for an AI task and the SQL blocks of its answer.

use std::fmt::Write as _;

use crate::ai::context::AiContext;

/// Who the provider is asked to be.
const ROLE: &str = "You are a SQL Server assistant inside a database client.";

/// Rules every request carries.
const RULES: &[&str] = &[
    "Answer in T-SQL for Microsoft SQL Server.",
    "Put every SQL the user should run in a ```sql fenced block.",
    "Use only the tables and columns of the Schema section; when something you need is missing \
     there, say so instead of inventing it.",
];

/// The rule of a connection the read-only gate holds.
const READ_ONLY_RULE: &str = "This connection is read-only: never propose writes unless the user \
                              asks for them.";

/// Fewest backticks that fence a block.
const MIN_FENCE: usize = 3;

/// What Explain asks for.
const EXPLAIN: &str = "Explain the SQL of the SQL section, or the Selection section when there is \
                       one, step by step in the order it runs. No SQL block is needed.";

/// What Optimize asks for.
const OPTIMIZE: &str = "Give a faster equivalent of the SQL and say why it is faster. Its results \
                        must stay identical.";

/// What Format asks for.
const FORMAT: &str = "Format the SQL: uppercase keywords, one clause per line. Change nothing \
                      else.";

/// What FixError asks for.
const FIX_ERROR: &str = "Fix the SQL so it no longer causes the error of the Last error section.";

/// What the user asked the AI to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    /// A question in the user's own words, answered with SQL.
    Ask(String),
    /// What the SQL, or the selection, does.
    Explain,
    /// A faster equivalent of the SQL, with the reason.
    Optimize,
    /// The same SQL, formatted.
    Format,
    /// The SQL, repaired for the last error.
    FixError,
}

/// The full prompt: role + rules (T-SQL for SQL Server, answer SQL in ```sql blocks, never invent
/// tables) + rendered context + the task.
pub fn prompt(task: &Task, context: &AiContext) -> String {
    let mut out = String::from(ROLE);
    out.push_str("\n\n## Rules\n");
    for rule in rules(context) {
        let _ = writeln!(out, "- {rule}");
    }
    let context = context.render();
    if !context.is_empty() {
        out.push('\n');
        out.push_str(&context);
    }
    out.push_str("\n## Task\n");
    let _ = writeln!(out, "{}", text(task));
    out
}

/// Every ```sql (or untagged ```) fenced block of `answer`, trimmed, in order; empty blocks are
/// left out.
pub fn sql_blocks(answer: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut open: Option<Fence> = None;
    for line in answer.lines() {
        let tag = tag(line);
        // A fence carrying no tag ends the block it meets, and opens an untagged one where none is
        // open, so the state decides what an empty tag means.
        match (open.take(), tag) {
            (Some(fence), Some("")) => close(&mut blocks, fence),
            (Some(mut fence), _) => {
                fence.body.push_str(line);
                fence.body.push('\n');
                open = Some(fence);
            }
            (None, Some(tag)) => {
                open = Some(Fence {
                    sql: asks_for_sql(tag),
                    body: String::new(),
                });
            }
            (None, None) => {}
        }
    }
    if let Some(fence) = open {
        close(&mut blocks, fence);
    }
    blocks
}

/// The rules of this session: the fixed ones, plus the one a read-only connection adds.
fn rules(context: &AiContext) -> impl Iterator<Item = &'static str> {
    RULES
        .iter()
        .copied()
        .chain(context.read_only.then_some(READ_ONLY_RULE))
}

/// The instruction one task sends.
fn text(task: &Task) -> &str {
    match task {
        Task::Ask(question) => question,
        Task::Explain => EXPLAIN,
        Task::Optimize => OPTIMIZE,
        Task::Format => FORMAT,
        Task::FixError => FIX_ERROR,
    }
}

/// A fenced block being read: whether its tag asks for SQL, and its lines so far.
struct Fence {
    sql: bool,
    body: String,
}

/// The tag of a fence line, None when the line is not a fence; empty when it carries no language.
fn tag(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let fence = line.bytes().take_while(|byte| *byte == b'`').count();
    (fence >= MIN_FENCE).then(|| line[fence..].trim())
}

/// Whether a fence tag asks for SQL: `sql` in any case, or no tag at all.
fn asks_for_sql(tag: &str) -> bool {
    tag.is_empty() || tag.eq_ignore_ascii_case("sql")
}

/// Adds `fence` to `blocks` when it asks for SQL and holds something.
fn close(blocks: &mut Vec<String>, fence: Fence) {
    if !fence.sql {
        return;
    }
    let body = fence.body.trim().to_owned();
    if !body.is_empty() {
        blocks.push(body);
    }
}

#[cfg(test)]
mod tests {
    use super::{Task, prompt, sql_blocks};
    use crate::ai::context::AiContext;
    use crate::conn::config::DbKey;
    use crate::db::catalog::{CatalogObject, Item, ObjectKind};
    use crate::store::profiles::Environment;

    /// A read-only session on a test server, with `sql` in the editor and nothing else.
    fn context(sql: &str) -> AiContext {
        AiContext {
            database: Some(DbKey {
                server_name: "example.test".to_owned(),
                database: "ERP".to_owned(),
            }),
            environment: Some(Environment::Test),
            read_only: true,
            sql: sql.to_owned(),
            selection: None,
            last_error: None,
            tables: Vec::new(),
            result: None,
        }
    }

    /// The task section of the prompt, the part below `## Task`.
    fn task_of(task: &Task, context: &AiContext) -> String {
        let prompt = prompt(task, context);
        let (_, task) = prompt.split_once("## Task\n").unwrap();
        task.trim_end().to_owned()
    }

    // The whole prompt at once: role, rules, schema, SQL and the question in the user's own words,
    // in this order — a section dropped, reordered or wrapped loses the provider its instructions.
    #[test]
    fn prompt_of_an_ask_on_a_read_only_session() {
        let mut context = context("SELECT id FROM orders");
        context.tables = vec![CatalogObject {
            schema: "dbo".to_owned(),
            name: "orders".to_owned(),
            kind: ObjectKind::Table,
            columns: vec![Item {
                name: "id".to_owned(),
                detail: "int".to_owned(),
            }],
        }];
        assert_eq!(
            prompt(&Task::Ask("which orders are late?".to_owned()), &context),
            r#"You are a SQL Server assistant inside a database client.

## Rules
- Answer in T-SQL for Microsoft SQL Server.
- Put every SQL the user should run in a ```sql fenced block.
- Use only the tables and columns of the Schema section; when something you need is missing there, say so instead of inventing it.
- This connection is read-only: never propose writes unless the user asks for them.

## Database
- server: example.test
- database: ERP
- environment: tst
- read-only: yes

## Schema
CREATE TABLE [dbo].[orders] ([id] int)

## SQL
```sql
SELECT id FROM orders
```

## Task
which orders are late?
"#
        );
    }

    // The rule travels with the connection: always on, it makes the model refuse writes on a box
    // that allows them; never on, it proposes DELETEs on a read-only one.
    #[test]
    fn the_read_only_rule_travels_only_with_a_read_only_connection() {
        let mut writable = context("SELECT 1");
        writable.read_only = false;
        assert!(
            !prompt(&Task::Ask("delete them".to_owned()), &writable)
                .contains("never propose writes")
        );
        assert!(
            prompt(&Task::Ask("delete them".to_owned()), &context("SELECT 1"))
                .contains("never propose writes")
        );
    }

    // A loose substring per task lets a weakened instruction through: each text is pinned whole,
    // because the AC names the clauses the provider has to be given.
    #[test]
    fn every_task_carries_its_own_instruction() {
        let context = context("SELECT 1");
        assert_eq!(
            task_of(&Task::Explain, &context),
            "Explain the SQL of the SQL section, or the Selection section when there is one, step \
             by step in the order it runs. No SQL block is needed."
        );
        assert_eq!(
            task_of(&Task::Optimize, &context),
            "Give a faster equivalent of the SQL and say why it is faster. Its results must stay \
             identical."
        );
        assert_eq!(
            task_of(&Task::Format, &context),
            "Format the SQL: uppercase keywords, one clause per line. Change nothing else."
        );
        assert_eq!(
            task_of(&Task::FixError, &context),
            "Fix the SQL so it no longer causes the error of the Last error section."
        );
    }

    // An unconnected session with an empty editor renders no context: the task still follows the
    // rules, with one blank line between them and no empty section left behind.
    #[test]
    fn prompt_of_an_empty_context_holds_rules_and_task_only() {
        let empty = AiContext {
            database: None,
            environment: None,
            read_only: false,
            sql: String::new(),
            selection: None,
            last_error: None,
            tables: Vec::new(),
            result: None,
        };
        assert_eq!(
            prompt(&Task::Format, &empty),
            r#"You are a SQL Server assistant inside a database client.

## Rules
- Answer in T-SQL for Microsoft SQL Server.
- Put every SQL the user should run in a ```sql fenced block.
- Use only the tables and columns of the Schema section; when something you need is missing there, say so instead of inventing it.

## Task
Format the SQL: uppercase keywords, one clause per line. Change nothing else.
"#
        );
    }

    // The panel offers Insert, Replace and Run per block: an untagged block dropped, blocks out of
    // order, or the model's blank lines kept around the SQL all break what the user then clicks.
    #[test]
    fn sql_and_untagged_blocks_come_back_trimmed_and_in_order() {
        assert_eq!(
            sql_blocks(
                "first:\n```sql\n\nSELECT 1;\n\n```\nthen:\n```\n  SELECT 2;\n  ```\n\
                 and that is all."
            ),
            vec!["SELECT 1;", "SELECT 2;"]
        );
    }

    // A ```json or ```text block is not SQL: the panel would offer to run a JSON blob. A tag in
    // another case is SQL, and a longer fence is still a fence.
    #[test]
    fn only_an_sql_or_empty_tag_opens_a_block() {
        assert_eq!(
            sql_blocks(
                r#"```json
{"a": 1}
```
```SQL
SELECT 1
```
```text
SELECT 2
```
````sql
SELECT 3
```"#
            ),
            vec!["SELECT 1", "SELECT 3"]
        );
    }

    // While the answer streams, its last block has no closing fence yet: waiting for one would hide
    // the SQL until the answer is finished.
    #[test]
    fn an_unclosed_final_block_counts() {
        assert_eq!(
            sql_blocks("```sql\nSELECT id\nFROM orders"),
            ["SELECT id\nFROM orders"]
        );
    }

    // A streamed ```json block has no closing fence yet either: still not SQL, so it yields nothing
    // rather than a block the panel offers to run.
    #[test]
    fn an_unclosed_block_of_another_language_yields_nothing() {
        assert_eq!(sql_blocks("```json\n{\"a\": 1}"), Vec::<String>::new());
    }

    // A model that numbers its steps indents the fence: reading only fences at column 0 leaves the
    // user with nothing to insert.
    #[test]
    fn an_indented_fence_still_opens_a_block() {
        assert_eq!(
            sql_blocks("1. like this:\n   ```sql\n   SELECT 1\n   ```\n"),
            ["SELECT 1"]
        );
    }

    // An empty ```sql block would give the panel a button that inserts nothing.
    #[test]
    fn an_empty_block_is_left_out() {
        assert_eq!(sql_blocks("```sql\n\n```"), Vec::<String>::new());
    }
}
