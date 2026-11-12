//! A compact, row-free summary of an execution plan for the AI.

use std::fmt::Write as _;

use crate::model::plan::{MissingIndex, Plan, PlanNode};
use crate::sql::lex::{TokenKind, tokenize};

/// Characters the summary holds at most.
const BUDGET: usize = 4000;

/// Characters of the statement the summary holds at most.
const MAX_STATEMENT_CHARS: usize = 400;

/// Characters of one operator or finding line the summary holds at most.
const MAX_LINE_CHARS: usize = 160;

/// Characters kept free for the line that counts the operators left out.
const TRAILER: usize = 40;

/// Operators the summary lists at most: the ones that cost the most.
const MAX_OPERATORS: usize = 30;

/// Missing indexes the summary lists at most.
const MAX_MISSING_INDEXES: usize = 3;

/// Findings (warnings and skew) the summary lists at most.
const MAX_FINDINGS: usize = 10;

/// An actual row count this far above or below the estimate is a finding.
const SKEW_FACTOR: f64 = 10.0;

/// What replaces a literal in the statement.
const MASK: &str = "?";

/// What stands in for a statement that cannot be masked safely.
const STATEMENT_HIDDEN: &str = "(statement not shown)";

/// An operator of the tree with its depth-first position and depth.
struct Operator<'a> {
    index: usize,
    depth: usize,
    node: &'a PlanNode,
}

/// The summary of `plan` for a provider: statement with every literal masked, the operators that
/// cost the most, warnings, estimate skew, missing indexes. No row data; actual row counts appear
/// only when the plan has them. Never longer than the fixed budget.
pub fn plan_summary(plan: &Plan) -> String {
    let operators = operators(&plan.roots);
    let actual = operators
        .iter()
        .any(|operator| operator.node.actual_rows.is_some());

    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} plan, total cost {:.4}",
        if actual { "Actual" } else { "Estimated" },
        plan.total_cost
    );
    if !actual {
        out.push_str("Row counts are the optimiser's estimates.\n");
    }
    let _ = writeln!(out, "Statement: {}", masked(&plan.statement));
    let properties = &plan.properties;
    if let Some(dop) = properties.dop {
        let _ = writeln!(out, "Degree of parallelism: {dop}");
    }
    if let Some(grant) = properties.memory_grant_kb {
        let _ = writeln!(out, "Memory grant: {grant} KB");
    }
    if let Some(version) = properties.ce_version {
        let _ = writeln!(out, "Cardinality estimator: {version}");
    }

    let findings = findings(&operators);
    if !findings.is_empty() {
        out.push_str("\nWarnings:\n");
        for finding in findings.iter().take(MAX_FINDINGS) {
            let _ = writeln!(out, "- {}", cut(finding, MAX_LINE_CHARS));
        }
    }
    if !plan.missing_indexes.is_empty() {
        out.push_str("\nMissing indexes:\n");
        for hint in plan.missing_indexes.iter().take(MAX_MISSING_INDEXES) {
            let _ = writeln!(out, "- {}", cut(&missing_index(hint), MAX_LINE_CHARS));
        }
    }

    out.push_str("\nOperators (most expensive, in plan order):\n");
    let lines: Vec<String> = operators
        .iter()
        .map(|operator| cut(&operator_line(operator, plan.total_cost), MAX_LINE_CHARS))
        .collect();
    let shown = most_expensive(
        &operators,
        &lines,
        BUDGET.saturating_sub(out.chars().count() + TRAILER),
    );
    for (operator, line) in operators.iter().zip(&lines) {
        if shown.contains(&operator.index) {
            let _ = writeln!(out, "{line}");
        }
    }
    if operators.len() > shown.len() {
        let _ = writeln!(out, "… {} more operators", operators.len() - shown.len());
    }
    cut(&out, BUDGET)
}

/// Every operator of `roots`, depth first.
fn operators(roots: &[PlanNode]) -> Vec<Operator<'_>> {
    fn walk<'a>(node: &'a PlanNode, depth: usize, out: &mut Vec<Operator<'a>>) {
        out.push(Operator {
            index: out.len(),
            depth,
            node,
        });
        for child in &node.children {
            walk(child, depth + 1, out);
        }
    }
    let mut out = Vec::new();
    for root in roots {
        walk(root, 0, &mut out);
    }
    out
}

/// The positions of the operators with the highest own cost whose `lines` fit in `room`
/// characters, at most `MAX_OPERATORS`.
fn most_expensive(operators: &[Operator<'_>], lines: &[String], mut room: usize) -> Vec<usize> {
    let mut ranked: Vec<&Operator<'_>> = operators.iter().collect();
    ranked.sort_by(|a, b| b.node.own_cost.total_cmp(&a.node.own_cost));
    let mut shown = Vec::new();
    for operator in ranked.into_iter().take(MAX_OPERATORS) {
        let needed = lines[operator.index].chars().count() + 1;
        if needed > room {
            break;
        }
        room -= needed;
        shown.push(operator.index);
    }
    shown
}

/// One operator as a line: indent, name, object, rows, own cost share.
fn operator_line(operator: &Operator<'_>, total: f64) -> String {
    let node = operator.node;
    let mut line = format!("{}{}", "  ".repeat(operator.depth.min(8)), node.physical_op);
    if node.logical_op != node.physical_op {
        let _ = write!(line, " ({})", node.logical_op);
    }
    if let Some(object) = &node.object {
        let _ = write!(line, " on {object}");
    }
    let _ = write!(line, ", est {:.0} rows", node.estimated_rows);
    if let Some(actual) = node.actual_rows {
        let _ = write!(line, ", actual {actual} rows");
    }
    if total > 0.0 {
        let _ = write!(line, ", {:.0}% of cost", node.own_cost / total * 100.0);
    }
    line
}

/// The warnings of every operator, and for actual plans the estimates that are far off.
fn findings(operators: &[Operator<'_>]) -> Vec<String> {
    let mut found = Vec::new();
    for operator in operators {
        let node = operator.node;
        let at = match &node.object {
            Some(object) => format!("{} on {object}", node.physical_op),
            None => node.physical_op.clone(),
        };
        for warning in &node.warnings {
            found.push(format!("{warning} — {at}"));
        }
        if let Some(actual) = node.actual_rows
            && let Some(text) = skew(node.estimated_rows, actual)
        {
            found.push(format!("{text} — {at}"));
        }
    }
    found
}

/// The skew of an estimate in words, None while it is within `SKEW_FACTOR`.
fn skew(estimated: f64, actual: u64) -> Option<String> {
    let actual = actual as f64;
    if actual <= estimated * SKEW_FACTOR && actual >= estimated / SKEW_FACTOR {
        return None;
    }
    let (high, low) = if actual > estimated {
        (actual, estimated)
    } else {
        (estimated, actual)
    };
    Some(if low > 0.0 {
        format!("estimate off {:.0}×", high / low)
    } else {
        "estimate off, one side is zero rows".to_owned()
    })
}

/// A missing index as a line: impact, table, key and included columns.
fn missing_index(hint: &MissingIndex) -> String {
    let keys: Vec<&str> = hint
        .equality
        .iter()
        .chain(&hint.inequality)
        .map(String::as_str)
        .collect();
    let mut line = format!(
        "{:.0}% impact on {} keys ({})",
        hint.impact,
        hint.table,
        keys.join(", ")
    );
    if !hint.include.is_empty() {
        let _ = write!(line, " include ({})", hint.include.join(", "));
    }
    line
}

/// `statement` on one line with every string and number replaced by a mask, cut to
/// `MAX_STATEMENT_CHARS`; a statement that does not tokenize is not shown at all.
fn masked(statement: &str) -> String {
    let Ok(tokens) = tokenize(statement) else {
        return STATEMENT_HIDDEN.to_owned();
    };
    let words: Vec<&str> = tokens
        .iter()
        .map(|token| match token.kind {
            TokenKind::String | TokenKind::Number => MASK,
            _ => token.text,
        })
        .collect();
    cut(&words.join(" "), MAX_STATEMENT_CHARS)
}

/// `text` cut to `max` characters, with an ellipsis where it was cut.
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(max - 1).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::plan::PlanProperties;

    fn node(op: &str, estimated: f64, actual: Option<u64>, cost: f64) -> PlanNode {
        PlanNode {
            physical_op: op.to_owned(),
            logical_op: op.to_owned(),
            object: None,
            estimated_rows: estimated,
            actual_rows: actual,
            subtree_cost: cost,
            own_cost: cost,
            warnings: Vec::new(),
            children: Vec::new(),
        }
    }

    fn plan(statement: &str, roots: Vec<PlanNode>) -> Plan {
        Plan {
            statement: statement.to_owned(),
            total_cost: 10.0,
            roots,
            missing_indexes: Vec::new(),
            properties: PlanProperties::default(),
        }
    }

    // a literal in the statement is customer data and must not reach the provider
    #[test]
    fn literals_of_the_statement_are_masked() {
        let plan = plan(
            "SELECT id FROM dbo.orders WHERE email = N'jan@example.test' AND total > 1234.5",
            vec![node("Table Scan", 5.0, None, 1.0)],
        );
        let summary = plan_summary(&plan);
        assert!(!summary.contains("example.test"), "{summary}");
        assert!(!summary.contains("1234"), "{summary}");
        assert!(summary.contains("email = ?"), "{summary}");
    }

    // an estimated plan carries no actual row counts, so the summary must not claim any
    #[test]
    fn an_estimated_plan_makes_no_actual_row_claims() {
        let mut scan = node("Table Scan", 5.0, None, 1.0);
        scan.warnings.push("NoJoinPredicate".to_owned());
        let summary = plan_summary(&plan("SELECT 1", vec![scan]));
        assert!(!summary.to_lowercase().contains("actual"), "{summary}");
        assert!(summary.contains("est 5 rows"), "{summary}");
        assert!(!summary.contains("estimate off"), "{summary}");
    }

    // an actual plan reports what was read and flags an estimate that was far off
    #[test]
    fn an_actual_plan_reports_actual_rows_and_skew() {
        let summary = plan_summary(&plan(
            "SELECT 1",
            vec![node("Index Seek", 10.0, Some(1000), 1.0)],
        ));
        assert!(summary.starts_with("Actual plan"), "{summary}");
        assert!(summary.contains("actual 1000 rows"), "{summary}");
        assert!(summary.contains("estimate off 100×"), "{summary}");
    }

    // a huge plan must not grow the prompt without bound, and the costliest operator must survive
    #[test]
    fn the_summary_stays_under_the_budget_and_keeps_the_costliest_operator() {
        let mut children: Vec<PlanNode> = (0..500)
            .map(|index| {
                let mut child = node(&format!("Compute Scalar {index}"), 1.0, None, 0.001);
                child.object = Some(format!("[db].[dbo].[{}]", "t".repeat(300)));
                child.warnings = vec!["ColumnsWithNoStatistics".to_owned(); 3];
                child
            })
            .collect();
        children.push(node("Hash Match Costly", 1.0, None, 9.0));
        let mut root = node("Nested Loops", 1.0, None, 0.1);
        root.children = children;
        let mut big = plan(&"SELECT ".repeat(2000), vec![root]);
        big.missing_indexes = (0..50)
            .map(|index| MissingIndex {
                impact: 50.0,
                table: format!("[dbo].[t{index}]"),
                equality: vec!["a".repeat(500)],
                inequality: Vec::new(),
                include: Vec::new(),
            })
            .collect();
        let summary = plan_summary(&big);
        assert!(summary.chars().count() <= BUDGET, "{}", summary.len());
        assert!(summary.contains("Hash Match Costly"), "{summary}");
    }

    // a statement that cannot be tokenized might hide a literal; it is left out entirely
    #[test]
    fn an_unmaskable_statement_is_not_shown() {
        let summary = plan_summary(&plan("SELECT 'secret", vec![node("Scan", 1.0, None, 1.0)]));
        assert!(!summary.contains("secret"), "{summary}");
    }
}
