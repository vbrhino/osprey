//! A showplan XML document as a tree of operators.

use roxmltree::Node;

/// The parts of an `Object` element, in the order they are joined.
const OBJECT_PARTS: [&str; 4] = ["Database", "Schema", "Table", "Index"];

/// One operator of an execution plan, with everything below it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanNode {
    /// The operator as the optimiser names it, e.g. `Hash Match`.
    pub physical_op: String,
    /// The logical operation, e.g. `Inner Join`.
    pub logical_op: String,
    /// The object the operator reads: `[db].[schema].[table].[index]`, absent parts left out.
    pub object: Option<String>,
    /// Rows the optimiser expects from this operator.
    pub estimated_rows: f64,
    /// Rows this operator produced, summed over its threads; None in an estimated plan.
    pub actual_rows: Option<u64>,
    /// Cost of this operator and everything below it.
    pub subtree_cost: f64,
    /// Cost of this operator alone: `subtree_cost` minus the subtree costs of its children.
    pub own_cost: f64,
    /// Warnings on this operator by element name, e.g. `NoJoinPredicate`.
    pub warnings: Vec<String>,
    /// The operators directly below this one.
    pub children: Vec<PlanNode>,
}

/// An index the optimiser asked for, from one `MissingIndexGroup`.
#[derive(Clone, Debug, PartialEq)]
pub struct MissingIndex {
    /// Estimated improvement of the statement in percent, as the optimiser gives it.
    pub impact: f64,
    /// The table as `[Schema].[Table]`, absent parts left out.
    pub table: String,
    /// Columns compared with `=`, in the order the optimiser lists them.
    pub equality: Vec<String>,
    /// Columns compared with `<`, `>` or a range.
    pub inequality: Vec<String>,
    /// Columns only read, stored in the leaf level.
    pub include: Vec<String>,
}

impl MissingIndex {
    /// A `CREATE INDEX` statement with the equality columns first, then the inequality columns, then `INCLUDE`.
    pub fn ddl(&self) -> String {
        let keys: Vec<&str> = self
            .equality
            .iter()
            .chain(&self.inequality)
            .map(String::as_str)
            .collect();
        let mut ddl = format!(
            "CREATE NONCLUSTERED INDEX [{}] ON {} ({})",
            self.index_name(&keys),
            self.table,
            keys.join(", ")
        );
        if !self.include.is_empty() {
            ddl.push_str(&format!(" INCLUDE ({})", self.include.join(", ")));
        }
        ddl
    }

    /// `IX_<table>_<key columns>` with brackets dropped and everything but letters and digits turned into `_`, at most 128 characters.
    fn index_name(&self, keys: &[&str]) -> String {
        let table = self.table.rsplit('.').next().unwrap_or_default();
        std::iter::once("IX")
            .chain(std::iter::once(table))
            .chain(keys.iter().copied())
            .collect::<Vec<_>>()
            .join("_")
            .chars()
            .filter(|c| !matches!(c, '[' | ']'))
            .map(|c| {
                if c.is_alphanumeric() || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .take(128)
            .collect()
    }
}

/// One statement of a showplan document: its text and the operator tree the optimiser chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// The statement as it was sent.
    pub statement: String,
    /// Total cost of this statement's plan.
    pub total_cost: f64,
    /// The operators at the top of the tree.
    pub roots: Vec<PlanNode>,
    /// The indexes the optimiser asked for, one per `MissingIndexGroup`.
    pub missing_indexes: Vec<MissingIndex>,
    /// What the server reports about the plan as a whole.
    pub properties: PlanProperties,
}

/// Facts about a whole plan that the operator tree does not carry; absent when the document omits them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanProperties {
    /// Memory in KB the query was granted, or desired when no grant is recorded.
    pub memory_grant_kb: Option<u64>,
    /// Degree of parallelism of the plan.
    pub dop: Option<u32>,
    /// Version of the cardinality estimator that built the plan, e.g. 150.
    pub ce_version: Option<u32>,
}

/// Parses showplan XML into one [`Plan`] per `StmtSimple`; invalid XML is an `Err`.
///
/// Elements are matched by local name, so the showplan namespace
/// `http://schemas.microsoft.com/sqlserver/2004/07/showplan` reads the same as a default namespace
/// and as a prefixed one.
pub fn parse_showplan(xml: &str) -> Result<Vec<Plan>, String> {
    let document = roxmltree::Document::parse(xml).map_err(|error| error.to_string())?;
    Ok(document
        .root_element()
        .descendants()
        .filter(|element| element.has_tag_name("StmtSimple"))
        .map(|statement| {
            let mut roots: Vec<PlanNode> = rel_ops(statement).into_iter().map(node).collect();
            if let Some(first) = roots.first_mut() {
                first.warnings.extend(plan_warnings(statement));
            }
            Plan {
                statement: attribute(statement, "StatementText"),
                total_cost: number(statement, "StatementSubTreeCost"),
                roots,
                missing_indexes: missing_indexes(statement),
                properties: properties(statement),
            }
        })
        .collect())
}

/// The memory grant, degree of parallelism and estimator version of a statement.
fn properties(statement: Node<'_, '_>) -> PlanProperties {
    let query_plan = child(statement, "QueryPlan");
    let memory = query_plan.and_then(|plan| child(plan, "MemoryGrantInfo"));
    let kilobytes = |name: &str| {
        memory
            .and_then(|info| info.attribute(name))
            .and_then(|value| value.parse::<u64>().ok())
    };
    PlanProperties {
        memory_grant_kb: kilobytes("GrantedMemory")
            .filter(|granted| *granted > 0)
            .or_else(|| kilobytes("DesiredMemory"))
            .or_else(|| kilobytes("SerialDesiredMemory")),
        dop: query_plan
            .and_then(|plan| plan.attribute("DegreeOfParallelism"))
            .and_then(|value| value.parse().ok()),
        ce_version: statement
            .attribute("CardinalityEstimationModelVersion")
            .and_then(|value| value.parse().ok()),
    }
}

/// One line of a side-by-side comparison: the operators at the same position in both trees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorRow<'a> {
    /// How deep the position sits in the tree; the top operators are 0.
    pub depth: usize,
    /// The operator of the left plan; None when only the right plan has this position.
    pub left: Option<&'a PlanNode>,
    /// The operator of the right plan; None when only the left plan has this position.
    pub right: Option<&'a PlanNode>,
    /// Whether the two differ in operator, object or warnings, or only one side has the position.
    pub differs: bool,
}

/// One line of the property table of a comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyRow {
    /// What is compared, e.g. `Cost`.
    pub name: &'static str,
    /// The value in the left plan, `-` when absent.
    pub left: String,
    /// The value in the right plan, `-` when absent.
    pub right: String,
    /// Whether the two values differ.
    pub differs: bool,
}

/// Two plans set side by side.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanDiff<'a> {
    /// The operators of both trees in depth-first order, paired by position.
    pub operators: Vec<OperatorRow<'a>>,
    /// Cost, rows, memory grant, degree of parallelism and estimator version of both plans.
    pub properties: Vec<PropertyRow>,
}

impl PlanDiff<'_> {
    /// Whether the plans agree in every operator and every property.
    pub fn is_identical(&self) -> bool {
        !self.operators.iter().any(|row| row.differs)
            && !self.properties.iter().any(|row| row.differs)
    }
}

/// Sets two plans side by side. Operators are paired by position: the n-th child of a pair of
/// operators meets the n-th child of the other, so an operator inserted early shifts the pairs
/// behind it.
pub fn diff_plans<'a>(left: &'a Plan, right: &'a Plan) -> PlanDiff<'a> {
    let mut operators = Vec::new();
    pair_siblings(&left.roots, &right.roots, 0, &mut operators);
    let property = |name, left: Option<String>, right: Option<String>| {
        let show = |value: Option<String>| value.unwrap_or_else(|| "-".to_owned());
        let (left, right) = (show(left), show(right));
        PropertyRow {
            name,
            differs: left != right,
            left,
            right,
        }
    };
    let rows = |plan: &Plan| {
        plan.roots
            .iter()
            .map(|root| root.estimated_rows)
            .sum::<f64>()
    };
    let properties = vec![
        property(
            "Cost",
            Some(format!("{:.4}", left.total_cost)),
            Some(format!("{:.4}", right.total_cost)),
        ),
        property(
            "Estimated rows",
            Some(rows(left).round().to_string()),
            Some(rows(right).round().to_string()),
        ),
        property(
            "Memory grant (KB)",
            left.properties.memory_grant_kb.map(|v| v.to_string()),
            right.properties.memory_grant_kb.map(|v| v.to_string()),
        ),
        property(
            "Degree of parallelism",
            left.properties.dop.map(|v| v.to_string()),
            right.properties.dop.map(|v| v.to_string()),
        ),
        property(
            "Cardinality estimator",
            left.properties.ce_version.map(|v| v.to_string()),
            right.properties.ce_version.map(|v| v.to_string()),
        ),
    ];
    PlanDiff {
        operators,
        properties,
    }
}

/// Pairs `left[i]` with `right[i]` for every position and walks their children; a position only one
/// side has yields the operators of its whole subtree against nothing.
fn pair_siblings<'a>(
    left: &'a [PlanNode],
    right: &'a [PlanNode],
    depth: usize,
    rows: &mut Vec<OperatorRow<'a>>,
) {
    for index in 0..left.len().max(right.len()) {
        let (l, r) = (left.get(index), right.get(index));
        let differs = match (l, r) {
            (Some(l), Some(r)) => {
                l.physical_op != r.physical_op || l.object != r.object || l.warnings != r.warnings
            }
            _ => true,
        };
        rows.push(OperatorRow {
            depth,
            left: l,
            right: r,
            differs,
        });
        pair_siblings(
            l.map_or(&[], |node| &node.children),
            r.map_or(&[], |node| &node.children),
            depth + 1,
            rows,
        );
    }
}

/// The element names under the `Warnings` of a statement's `QueryPlan`, where the server puts the
/// warnings of the whole plan (`PlanAffectingConvert`, `MemoryGrantWarning`, `ColumnsWithNoStatistics`).
/// They have no operator of their own, so [`parse_showplan`] shows them on the first root; a statement
/// without any operator drops them.
fn plan_warnings(statement: Node<'_, '_>) -> Vec<String> {
    child(statement, "QueryPlan")
        .map(warnings)
        .unwrap_or_default()
}

/// The `MissingIndexGroup`s of a statement; a group without a `MissingIndex` is skipped.
fn missing_indexes(statement: Node<'_, '_>) -> Vec<MissingIndex> {
    statement
        .descendants()
        .filter(|element| element.has_tag_name("MissingIndexGroup"))
        .filter_map(|group| {
            let index = child(group, "MissingIndex")?;
            let usage = |name: &str| -> Vec<String> {
                index
                    .children()
                    .filter(|group| group.is_element() && group.has_tag_name("ColumnGroup"))
                    .filter(|group| {
                        group
                            .attribute("Usage")
                            .is_some_and(|u| u.eq_ignore_ascii_case(name))
                    })
                    .flat_map(|group| group.children())
                    .filter(|column| column.is_element() && column.has_tag_name("Column"))
                    .filter_map(|column| column.attribute("Name").map(str::to_owned))
                    .collect()
            };
            let table: Vec<&str> = ["Schema", "Table"]
                .iter()
                .filter_map(|part| index.attribute(*part))
                .collect();
            Some(MissingIndex {
                impact: number(group, "Impact"),
                table: table.join("."),
                equality: usage("EQUALITY"),
                inequality: usage("INEQUALITY"),
                include: usage("INCLUDE"),
            })
        })
        .collect()
}

/// The nearest `RelOp` descendants of `element`: the search stops at every `RelOp` it finds, which
/// skips the operator's own element (`Hash`, `IndexScan`, …) without swallowing its subtree.
fn rel_ops<'a, 'doc>(element: Node<'a, 'doc>) -> Vec<Node<'a, 'doc>> {
    let mut ops = Vec::new();
    for child in element.children() {
        if !child.is_element() {
            continue;
        }
        if child.has_tag_name("RelOp") {
            ops.push(child);
        } else {
            ops.extend(rel_ops(child));
        }
    }
    ops
}

/// The `RelOp` and everything below it.
fn node(rel_op: Node<'_, '_>) -> PlanNode {
    let children = rel_ops(rel_op).into_iter().map(node).collect::<Vec<_>>();
    let subtree_cost = number(rel_op, "EstimatedTotalSubtreeCost");
    let children_cost: f64 = children.iter().map(|child| child.subtree_cost).sum();
    PlanNode {
        physical_op: attribute(rel_op, "PhysicalOp"),
        logical_op: attribute(rel_op, "LogicalOp"),
        object: object(rel_op),
        estimated_rows: number(rel_op, "EstimateRows"),
        actual_rows: actual_rows(rel_op),
        subtree_cost,
        own_cost: (subtree_cost - children_cost).max(0.0),
        warnings: warnings(rel_op),
        children,
    }
}

/// The first `Object` child joined into `[Database].[Schema].[Table].[Index]`; None when the
/// operator touches no object or the element names none of the parts.
fn object(rel_op: Node<'_, '_>) -> Option<String> {
    let object = child(rel_op, "Object")?;
    let parts: Vec<&str> = OBJECT_PARTS
        .iter()
        .filter_map(|part| object.attribute(*part))
        .collect();
    (!parts.is_empty()).then(|| parts.join("."))
}

/// Rows this operator produced: `ActualRows` summed over the `RunTimeCountersPerThread` of its own
/// `RunTimeInformation`, so a parent never counts the rows of the operators below it.
fn actual_rows(rel_op: Node<'_, '_>) -> Option<u64> {
    let counters: Vec<Node<'_, '_>> = child(rel_op, "RunTimeInformation")
        .into_iter()
        .flat_map(|information| {
            information.children().filter(|child| {
                child.is_element() && child.has_tag_name("RunTimeCountersPerThread")
            })
        })
        .collect();
    (!counters.is_empty()).then(|| {
        counters
            .iter()
            .map(|counter| counter.attribute("ActualRows").unwrap_or("0"))
            .filter_map(|rows| rows.parse::<u64>().ok())
            .sum()
    })
}

/// The element names under the `Warnings` element of an operator or a `QueryPlan`, e.g. `NoJoinPredicate`.
fn warnings(rel_op: Node<'_, '_>) -> Vec<String> {
    child(rel_op, "Warnings")
        .into_iter()
        .flat_map(|warnings| warnings.children())
        .filter(|warning| warning.is_element())
        .map(|warning| warning.tag_name().name().to_owned())
        .collect()
}

/// The first element child named `name`.
fn child<'a, 'doc>(parent: Node<'a, 'doc>, name: &str) -> Option<Node<'a, 'doc>> {
    parent
        .children()
        .find(|child| child.is_element() && child.has_tag_name(name))
}

/// An attribute as text, empty when absent.
fn attribute(element: Node<'_, '_>, name: &str) -> String {
    element.attribute(name).unwrap_or_default().to_owned()
}

/// A numeric attribute, 0 when absent or unreadable.
fn number(element: Node<'_, '_>, name: &str) -> f64 {
    element
        .attribute(name)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Estimated plan: two batches, the first a hash join over a scan and a nested-loops join.
    const ESTIMATED: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.6" Build="16.0.4015.1">
  <BatchSequence>
    <Batch>
      <Statements>
        <StmtSimple StatementText="SELECT * FROM dbo.orders AS o JOIN dbo.customers AS c ON c.id = o.customer_id JOIN dbo.shipments AS s ON s.order_id = o.id"
                    StatementSubTreeCost="4.5" StatementEstRows="128" StatementOptmLevel="FULL" Retries="0">
          <QueryPlan DegreeOfParallelism="0" CachedPlanSize="32" CompileTime="7" CompileCPU="7" CompileMemory="624">
            <RelOp NodeId="0" PhysicalOp="Hash Match" LogicalOp="Inner Join" EstimateRows="128"
                   EstimateCPU="0.5" AvgRowSize="80" EstimatedTotalSubtreeCost="4.5" Parallel="0"
                   EstimateRebinds="0" EstimateRewinds="0" EstimatedExecutionMode="Row">
              <OutputList>
                <ColumnReference Database="[example]" Schema="[dbo]" Table="[orders]" Column="customer_id" />
              </OutputList>
              <Warnings>
                <PlanAffectingConvert ConvertIssue="Cardinality Estimate" Expression="CONVERT_BIGINT([example].[dbo].[customers].[id])" />
                <NoJoinPredicate />
              </Warnings>
              <Hash>
                <RelOp NodeId="1" PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                       EstimateRows="1000" EstimateCPU="1" AvgRowSize="60" EstimatedTotalSubtreeCost="1.5" Parallel="0">
                  <Object Database="[example]" Schema="[dbo]" Table="[orders]" Index="[PK_orders]" IndexKind="Clustered" Storage="RowStore" />
                  <IndexScan Ordered="1" ScanDirection="FORWARD" Optimized="1" />
                </RelOp>
                <RelOp NodeId="2" PhysicalOp="Nested Loops" LogicalOp="Inner Join" EstimateRows="40"
                       EstimateCPU="0.5" AvgRowSize="70" EstimatedTotalSubtreeCost="2.5" Parallel="0">
                  <OutputList>
                    <ColumnReference Database="[example]" Schema="[dbo]" Table="[customers]" Column="id" />
                  </OutputList>
                  <NestedLoops>
                    <RelOp NodeId="3" PhysicalOp="Table Scan" LogicalOp="Table Scan"
                           EstimateRows="40" EstimateCPU="1.5" AvgRowSize="50" EstimatedTotalSubtreeCost="1.5" Parallel="0">
                      <Object Database="[example]" Schema="[dbo]" Table="[customers]" />
                      <TableScan Lookup="1" />
                      <Warnings>
                        <UnmatchedTableIndexHint />
                      </Warnings>
                    </RelOp>
                    <RelOp NodeId="4" PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                           EstimateRows="1" EstimateCPU="0.5" AvgRowSize="30" EstimatedTotalSubtreeCost="0.5" Parallel="0">
                      <Object Database="[example]" Schema="[dbo]" Table="[shipments]" Index="[PK_shipments]" IndexKind="Clustered" />
                      <Warnings />
                      <IndexScan Ordered="1" ScanDirection="FORWARD" Optimized="1" />
                    </RelOp>
                  </NestedLoops>
                </RelOp>
              </Hash>
            </RelOp>
            <MemoryGrantInfo SerialRequiredMemory="1024" SerialDesiredMemory="2048" GrantedMemory="0" MemoryUsed="0" />
            <OptimizerHardwareDependentProperties EstimatedAvailableMemoryGrant="262144" EstimatedPagesCached="65536" EstimatedAvailableDegreeOfParallelism="2" />
          </QueryPlan>
          <StatementSetOptions QUOTED_IDENTIFIER="true" ARITHABORT="true" ANSI_NULLS="true" />
        </StmtSimple>
      </Statements>
    </Batch>
    <Batch>
      <Statements>
        <StmtSimple StatementText="SELECT DB_NAME()" StatementSubTreeCost="0.25" StatementEstRows="1"
                    StatementOptmLevel="TRIVIAL" Retries="0">
          <QueryPlan DegreeOfParallelism="0">
            <RelOp NodeId="0" PhysicalOp="Compute Scalar" LogicalOp="Compute Scalar"
                   EstimateRows="1" EstimateCPU="0.25" AvgRowSize="12" EstimatedTotalSubtreeCost="0.25" Parallel="0">
              <ComputeScalar />
            </RelOp>
          </QueryPlan>
        </StmtSimple>
      </Statements>
    </Batch>
  </BatchSequence>
</ShowPlanXML>"#;

    /// Actual plan: a gather streams over a parallel scan with counters on two threads.
    const ACTUAL: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.6" Build="16.0.4015.1">
  <BatchSequence>
    <Batch>
      <Statements>
        <StmtSimple StatementText="SELECT id FROM dbo.orders" StatementSubTreeCost="1.5" StatementEstRows="1000">
          <QueryPlan DegreeOfParallelism="2">
            <RelOp NodeId="0" PhysicalOp="Parallelism" LogicalOp="Gather Streams"
                   EstimateRows="1000" EstimateCPU="0.5" EstimatedTotalSubtreeCost="1.5" Parallel="1">
              <OutputList>
                <ColumnReference Database="[example]" Schema="[dbo]" Table="[orders]" Column="id" />
              </OutputList>
              <RunTimeInformation>
                <RunTimeCountersPerThread Thread="0" ActualRows="900" ActualEndOfScans="1" ActualExecutions="1" />
              </RunTimeInformation>
              <Parallelism>
                <RelOp NodeId="1" PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                       EstimateRows="1000" EstimateCPU="1" EstimatedTotalSubtreeCost="1" Parallel="1">
                  <Object Database="[example]" Schema="[dbo]" Table="[orders]" Index="[PK_orders]" IndexKind="Clustered" />
                  <RunTimeInformation>
                    <RunTimeCountersPerThread Thread="0" ActualRows="600" ActualEndOfScans="1" ActualExecutions="1" />
                    <RunTimeCountersPerThread Thread="1" ActualRows="350" ActualEndOfScans="1" ActualExecutions="1" />
                  </RunTimeInformation>
                  <IndexScan Ordered="0" ScanDirection="FORWARD" Optimized="1" />
                </RelOp>
              </Parallelism>
            </RelOp>
            <MemoryGrantInfo SerialRequiredMemory="0" SerialDesiredMemory="0" GrantedMemory="0" MemoryUsed="0" />
          </QueryPlan>
        </StmtSimple>
      </Statements>
    </Batch>
  </BatchSequence>
</ShowPlanXML>"#;

    /// Three levels of operators, each nested in the element of the operator above it.
    const CHAIN: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.6" Build="16.0.4015.1">
  <BatchSequence>
    <Batch>
      <Statements>
        <StmtSimple StatementText="SELECT * FROM dbo.orders AS o JOIN dbo.customers AS c ON c.id = o.customer_id ORDER BY o.id"
                    StatementSubTreeCost="6" StatementEstRows="10" StatementOptmLevel="FULL">
          <QueryPlan DegreeOfParallelism="0">
            <RelOp NodeId="0" PhysicalOp="Sort" LogicalOp="Sort" EstimateRows="10" EstimatedTotalSubtreeCost="6">
              <Sort OrderBy="[example].[dbo].[orders].[id]">
                <RelOp NodeId="1" PhysicalOp="Nested Loops" LogicalOp="Inner Join" EstimateRows="10"
                       EstimatedTotalSubtreeCost="5">
                  <NestedLoops>
                    <RelOp NodeId="2" PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                           EstimateRows="10" EstimatedTotalSubtreeCost="2">
                      <Object Database="[example]" Schema="[dbo]" Table="[orders]" Index="[PK_orders]" />
                      <IndexScan Ordered="0" ScanDirection="FORWARD" />
                    </RelOp>
                  </NestedLoops>
                </RelOp>
              </Sort>
            </RelOp>
          </QueryPlan>
        </StmtSimple>
      </Statements>
    </Batch>
  </BatchSequence>
</ShowPlanXML>"#;

    /// A one-statement document around these operators, for the cases the fixtures cannot hold.
    fn showplan(operators: &str) -> String {
        format!(
            r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan"><BatchSequence><Batch><Statements><StmtSimple StatementText="SELECT 1" StatementSubTreeCost="1">{operators}</StmtSimple></Statements></Batch></BatchSequence></ShowPlanXML>"#
        )
    }

    /// A statement with two missing-index groups, columns listed out of order, and one statement without.
    const HINTS: &str = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
  <BatchSequence><Batch><Statements>
    <StmtSimple StatementText="SELECT 1" StatementSubTreeCost="1">
      <QueryPlan>
        <MissingIndexes>
          <MissingIndexGroup Impact="85.5">
            <MissingIndex Database="[example]" Schema="[dbo]" Table="[orders]">
              <ColumnGroup Usage="INCLUDE"><Column Name="[total]" ColumnId="4" /><Column Name="[note]" ColumnId="5" /></ColumnGroup>
              <ColumnGroup Usage="INEQUALITY"><Column Name="[created]" ColumnId="3" /></ColumnGroup>
              <ColumnGroup Usage="EQUALITY"><Column Name="[customer_id]" ColumnId="2" /><Column Name="[status]" ColumnId="6" /></ColumnGroup>
            </MissingIndex>
          </MissingIndexGroup>
          <MissingIndexGroup Impact="12">
            <MissingIndex Database="[example]" Schema="[dbo]" Table="[customers]">
              <ColumnGroup Usage="EQUALITY"><Column Name="[email]" ColumnId="2" /></ColumnGroup>
            </MissingIndex>
          </MissingIndexGroup>
        </MissingIndexes>
      </QueryPlan>
    </StmtSimple>
    <StmtSimple StatementText="SELECT 2" StatementSubTreeCost="1"><QueryPlan /></StmtSimple>
  </Statements></Batch></BatchSequence>
</ShowPlanXML>"#;

    // the DDL must follow the ColumnGroup usage, not the element order: key columns equality first, then inequality, then INCLUDE
    #[test]
    fn missing_index_ddl_lists_equality_then_inequality_then_include() {
        let plans = parse_showplan(HINTS).unwrap();
        assert_eq!(plans[0].missing_indexes.len(), 2, "all groups listed");
        assert_eq!(plans[0].missing_indexes[0].impact, 85.5);
        assert_eq!(
            plans[0].missing_indexes[0].ddl(),
            "CREATE NONCLUSTERED INDEX [IX_orders_customer_id_status_created] ON [dbo].[orders] \
             ([customer_id], [status], [created]) INCLUDE ([total], [note])"
        );
        assert_eq!(
            plans[0].missing_indexes[1].ddl(),
            "CREATE NONCLUSTERED INDEX [IX_customers_email] ON [dbo].[customers] ([email])"
        );
        assert!(
            plans[1].missing_indexes.is_empty(),
            "hints of another statement"
        );
    }

    fn estimated_plan() -> Plan {
        parse_showplan(ESTIMATED).unwrap().remove(0)
    }

    fn actual_plan() -> Plan {
        parse_showplan(ACTUAL).unwrap().remove(0)
    }

    // statements sit under Batch/Statements, so every statement of every batch yields its own plan
    #[test]
    fn one_plan_per_statement_with_its_own_cost() {
        let plans = parse_showplan(ESTIMATED).unwrap();
        assert_eq!(plans.len(), 2);
        assert_eq!(
            plans[0].statement,
            "SELECT * FROM dbo.orders AS o JOIN dbo.customers AS c ON c.id = o.customer_id \
             JOIN dbo.shipments AS s ON s.order_id = o.id"
        );
        assert_eq!(plans[0].total_cost, 4.5);
        assert_eq!(plans[1].statement, "SELECT DB_NAME()");
        assert_eq!(plans[1].total_cost, 0.25);
    }

    // a statement the optimiser made no plan for (SET, DECLARE) is still a statement
    #[test]
    fn a_statement_without_a_query_plan_is_a_plan_without_roots() {
        let plans = parse_showplan(
            r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
                 <BatchSequence><Batch><Statements>
                   <StmtSimple StatementText="SET NOCOUNT ON" StatementSubTreeCost="0">
                     <StatementSetOptions QUOTED_IDENTIFIER="true" ARITHABORT="true" />
                   </StmtSimple>
                 </Statements></Batch></BatchSequence>
               </ShowPlanXML>"#,
        )
        .unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].statement, "SET NOCOUNT ON");
        assert_eq!(plans[0].total_cost, 0.0);
        assert!(plans[0].roots.is_empty());
    }

    // a well-formed document holding no statement is an empty list of plans, not an error
    #[test]
    fn a_document_without_statements_is_empty() {
        let no_batches = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan"><BatchSequence /></ShowPlanXML>"#;
        assert!(parse_showplan(no_batches).unwrap().is_empty());
        let no_statements = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
                 <BatchSequence><Batch><Statements /></Batch></BatchSequence>
               </ShowPlanXML>"#;
        assert!(parse_showplan(no_statements).unwrap().is_empty());
    }

    // the scans sit inside their operator element, so children are the nearest RelOp descendants, not all of them
    #[test]
    fn children_are_the_nearest_relop_descendants() {
        let join = &estimated_plan().roots[0];
        assert_eq!(join.physical_op, "Hash Match");
        assert_eq!(join.logical_op, "Inner Join");
        assert_eq!(join.estimated_rows, 128.0);
        assert_eq!(join.children.len(), 2);
        assert_eq!(join.children[0].physical_op, "Clustered Index Scan");
        let loops = &join.children[1];
        assert_eq!(loops.physical_op, "Nested Loops");
        assert_eq!(loops.children.len(), 2);
        assert_eq!(loops.children[0].physical_op, "Table Scan");
        assert_eq!(loops.children[1].physical_op, "Clustered Index Scan");
        assert!(loops.children[0].children.is_empty());
    }

    // one operator per level, so a walk that collects every RelOp descendant hangs the grandchild on the root
    #[test]
    fn each_level_keeps_only_its_own_children() {
        let root = &parse_showplan(CHAIN).unwrap().remove(0).roots[0];
        assert_eq!(root.physical_op, "Sort");
        assert_eq!(root.children.len(), 1, "child count of the root");
        let loops = &root.children[0];
        assert_eq!(loops.physical_op, "Nested Loops");
        assert_eq!(
            loops.children.len(),
            1,
            "child count of the middle operator"
        );
        let scan = &loops.children[0];
        assert_eq!(scan.physical_op, "Clustered Index Scan");
        assert_eq!(scan.children.len(), 0, "child count of the grandchild");
        assert_eq!(
            scan.object.as_deref(),
            Some("[example].[dbo].[orders].[PK_orders]")
        );
        assert_eq!(loops.own_cost, 3.0, "own cost of the middle operator");
    }

    // a leaf's own cost is its subtree cost; every other node keeps only what its children do not account for
    #[test]
    fn own_cost_is_the_subtree_cost_minus_the_children() {
        let join = &estimated_plan().roots[0];
        assert_eq!(join.subtree_cost, 4.5);
        assert_eq!(join.own_cost, 0.5);
        let loops = &join.children[1];
        assert_eq!(loops.subtree_cost, 2.5);
        assert_eq!(loops.own_cost, 0.5);
        assert_eq!(loops.children[0].own_cost, 1.5);
    }

    // the server can report children that together cost more than their parent: own cost stops at 0
    #[test]
    fn own_cost_never_goes_below_zero() {
        let xml = showplan(
            r#"<RelOp PhysicalOp="Nested Loops" LogicalOp="Inner Join" EstimatedTotalSubtreeCost="1">
                 <NestedLoops>
                   <RelOp PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan" EstimatedTotalSubtreeCost="2" />
                 </NestedLoops>
               </RelOp>"#,
        );
        let join = &parse_showplan(&xml).unwrap().remove(0).roots[0];
        assert_eq!(join.subtree_cost, 1.0);
        assert_eq!(join.own_cost, 0.0);
    }

    // an Object without an Index must not leave an empty segment behind the last dot
    #[test]
    fn object_joins_the_parts_it_has() {
        let join = &estimated_plan().roots[0];
        assert_eq!(
            join.children[0].object.as_deref(),
            Some("[example].[dbo].[orders].[PK_orders]")
        );
        assert_eq!(
            join.children[1].children[0].object.as_deref(),
            Some("[example].[dbo].[customers]")
        );
        assert_eq!(join.object, None);
    }

    // a missing leading or middle part leaves no empty segment, and only the first Object child counts
    #[test]
    fn object_takes_only_the_first_object_child() {
        let xml = showplan(
            r#"<RelOp PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan">
                 <Object Schema="[dbo]" Table="[orders]" Index="[PK_orders]" />
               </RelOp>
               <RelOp PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan">
                 <Object Database="[example]" Table="[orders]" />
               </RelOp>
               <RelOp PhysicalOp="Merge Join" LogicalOp="Inner Join">
                 <Object Database="[example]" Schema="[dbo]" Table="[first]" />
                 <Object Database="[example]" Schema="[dbo]" Table="[second]" />
               </RelOp>
               <RelOp PhysicalOp="Table Scan" LogicalOp="Table Scan">
                 <Object IndexKind="Heap" />
               </RelOp>"#,
        );
        let plan = parse_showplan(&xml).unwrap().remove(0);
        assert_eq!(
            plan.roots[0].object.as_deref(),
            Some("[dbo].[orders].[PK_orders]"),
            "no Database"
        );
        assert_eq!(
            plan.roots[1].object.as_deref(),
            Some("[example].[orders]"),
            "no Schema"
        );
        assert_eq!(
            plan.roots[2].object.as_deref(),
            Some("[example].[dbo].[first]"),
            "second Object ignored"
        );
        assert_eq!(plan.roots[3].object, None, "Object naming no part");
    }

    // a parallel operator reports its rows per thread, so its rows are the sum over the threads
    #[test]
    fn actual_rows_sums_the_threads() {
        let scan = &actual_plan().roots[0].children[0];
        assert_eq!(scan.actual_rows, Some(950));
        assert_eq!(estimated_plan().roots[0].actual_rows, None);
    }

    // a parent has its own counters; counting the ones of the operators below it would double the rows
    #[test]
    fn actual_rows_ignores_the_counters_of_lower_operators() {
        assert_eq!(actual_plan().roots[0].actual_rows, Some(900));
    }

    // a counter without ActualRows is zero rows, a RunTimeInformation without counters is no actual plan
    #[test]
    fn actual_rows_without_a_row_count_or_without_counters() {
        let xml = showplan(
            r#"<RelOp PhysicalOp="Table Scan" LogicalOp="Table Scan">
                 <RunTimeInformation>
                   <RunTimeCountersPerThread Thread="0" ActualEndOfScans="1" ActualExecutions="1" />
                 </RunTimeInformation>
               </RelOp>
               <RelOp PhysicalOp="Table Scan" LogicalOp="Table Scan">
                 <RunTimeInformation />
               </RelOp>"#,
        );
        let plan = parse_showplan(&xml).unwrap().remove(0);
        assert_eq!(
            plan.roots[0].actual_rows,
            Some(0),
            "counter without ActualRows"
        );
        assert_eq!(
            plan.roots[1].actual_rows, None,
            "RunTimeInformation without counters"
        );
    }

    // a warning is its element name, in order, and belongs to its own operator only
    #[test]
    fn warnings_are_the_child_element_names() {
        let join = &estimated_plan().roots[0];
        assert_eq!(join.warnings, ["PlanAffectingConvert", "NoJoinPredicate"]);
        let loops = &join.children[1];
        assert!(loops.warnings.is_empty(), "warning of the scan below");
        assert_eq!(loops.children[0].warnings, ["UnmatchedTableIndexHint"]);
        assert!(
            loops.children[1].warnings.is_empty(),
            "empty Warnings element"
        );
    }

    // a plan written with a prefixed showplan namespace must parse like one with a default namespace
    #[test]
    fn elements_are_matched_by_local_name() {
        let xml = r#"<sp:ShowPlanXML xmlns:sp="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
  <sp:BatchSequence><sp:Batch><sp:Statements>
    <sp:StmtSimple StatementText="SELECT 1" StatementSubTreeCost="0.5">
      <sp:QueryPlan>
        <sp:RelOp PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                  EstimateRows="1" EstimatedTotalSubtreeCost="0.5">
          <sp:Object Database="[example]" Schema="[dbo]" Table="[orders]" Index="[PK_orders]" />
          <sp:RunTimeInformation>
            <sp:RunTimeCountersPerThread Thread="0" ActualRows="7" ActualEndOfScans="1" ActualExecutions="1" />
          </sp:RunTimeInformation>
          <sp:Warnings>
            <sp:NoJoinPredicate />
          </sp:Warnings>
          <sp:IndexScan Ordered="1" />
        </sp:RelOp>
      </sp:QueryPlan>
    </sp:StmtSimple>
  </sp:Statements></sp:Batch></sp:BatchSequence>
</sp:ShowPlanXML>"#;
        let plan = parse_showplan(xml).unwrap().remove(0);
        assert_eq!(plan.statement, "SELECT 1");
        let scan = &plan.roots[0];
        assert_eq!(scan.physical_op, "Clustered Index Scan");
        assert_eq!(
            scan.object.as_deref(),
            Some("[example].[dbo].[orders].[PK_orders]")
        );
        assert_eq!(scan.actual_rows, Some(7));
        assert_eq!(scan.warnings, ["NoJoinPredicate"]);
    }

    // a truncated document must be an error, not an empty list of plans
    #[test]
    fn invalid_xml_is_an_error() {
        assert!(parse_showplan("<ShowPlanXML><Batch>").is_err());
    }

    // the server reports a conversion on the whole plan, not on an operator: without lifting it onto
    // the tree the plan view never sees it
    #[test]
    fn plan_level_warnings_land_on_the_first_root_only() {
        let xml = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan"><BatchSequence><Batch><Statements>
          <StmtSimple StatementText="SELECT 1" StatementSubTreeCost="1">
            <QueryPlan>
              <Warnings><PlanAffectingConvert ConvertIssue="Seek Plan" /></Warnings>
              <RelOp NodeId="0" PhysicalOp="Table Scan" LogicalOp="Table Scan" EstimateRows="1" EstimatedTotalSubtreeCost="1" />
              <RelOp NodeId="1" PhysicalOp="Table Scan" LogicalOp="Table Scan" EstimateRows="1" EstimatedTotalSubtreeCost="1" />
            </QueryPlan>
          </StmtSimple></Statements></Batch></BatchSequence></ShowPlanXML>"#;
        let plans = parse_showplan(xml).expect("parses");
        assert_eq!(plans[0].roots[0].warnings, ["PlanAffectingConvert"]);
        assert!(plans[0].roots[1].warnings.is_empty());
    }

    // the first root keeps its own warnings next to the plan's, and each statement lifts only its own
    #[test]
    fn plan_warnings_add_to_operator_warnings_per_statement() {
        let xml = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan"><BatchSequence><Batch><Statements>
          <StmtSimple StatementText="a" StatementSubTreeCost="1">
            <QueryPlan>
              <Warnings><MemoryGrantWarning GrantWarningKind="Excessive Grant" /></Warnings>
              <RelOp NodeId="0" PhysicalOp="Hash Match" LogicalOp="Inner Join" EstimateRows="1" EstimatedTotalSubtreeCost="1">
                <Warnings><NoJoinPredicate /></Warnings>
              </RelOp>
            </QueryPlan>
          </StmtSimple>
          <StmtSimple StatementText="b" StatementSubTreeCost="1">
            <QueryPlan>
              <Warnings><ColumnsWithNoStatistics /></Warnings>
              <RelOp NodeId="0" PhysicalOp="Table Scan" LogicalOp="Table Scan" EstimateRows="1" EstimatedTotalSubtreeCost="1" />
            </QueryPlan>
          </StmtSimple></Statements></Batch></BatchSequence></ShowPlanXML>"#;
        let plans = parse_showplan(xml).expect("parses");
        assert_eq!(
            plans[0].roots[0].warnings,
            ["NoJoinPredicate", "MemoryGrantWarning"]
        );
        assert_eq!(plans[1].roots[0].warnings, ["ColumnsWithNoStatistics"]);
    }

    // two reads of the same plan must not cry difference, or every compare opens with noise
    #[test]
    fn identical_plans_have_no_differences() {
        let plan = estimated_plan();
        let again = estimated_plan();
        let diff = diff_plans(&plan, &again);
        assert!(diff.is_identical());
    }

    // a seek turned into a scan is the change the compare exists to show: only that pair may light up
    #[test]
    fn a_seek_against_a_scan_on_the_same_table_is_the_one_highlighted_pair() {
        let scan = estimated_plan();
        let seek = parse_showplan(&ESTIMATED.replacen(
            "PhysicalOp=\"Clustered Index Scan\"",
            "PhysicalOp=\"Clustered Index Seek\"",
            1,
        ))
        .unwrap()
        .remove(0);
        let diff = diff_plans(&scan, &seek);
        assert!(!diff.is_identical());
        let differing: Vec<_> = diff.operators.iter().filter(|row| row.differs).collect();
        assert_eq!(differing.len(), 1);
        assert_eq!(
            differing[0].left.map(|n| n.physical_op.as_str()),
            Some("Clustered Index Scan")
        );
        assert_eq!(
            differing[0].right.map(|n| n.physical_op.as_str()),
            Some("Clustered Index Seek")
        );
        assert_eq!(
            differing[0].left.and_then(|n| n.object.clone()),
            differing[0].right.and_then(|n| n.object.clone())
        );
    }

    // an operator one plan lacks must show against an empty side, with its subtree, not vanish
    #[test]
    fn operators_only_one_plan_has_stand_against_nothing() {
        let full = estimated_plan();
        let mut short = full.clone();
        short.roots[0].children.truncate(1);
        let diff = diff_plans(&full, &short);
        let missing: Vec<_> = diff
            .operators
            .iter()
            .filter(|row| row.right.is_none())
            .collect();
        assert_eq!(
            missing.len(),
            3,
            "the nested loops and the two scans below it"
        );
        assert!(missing.iter().all(|row| row.differs));
    }

    /// One statement whose plan has `operator` as its only operator, with these extra parts.
    fn statement_plan(
        statement_attributes: &str,
        query_plan: &str,
        rows: u32,
        extra: &str,
    ) -> Plan {
        parse_showplan(&format!(
            r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
                 <BatchSequence><Batch><Statements>
                   <StmtSimple StatementText="q" StatementSubTreeCost="1" {statement_attributes}>
                     <QueryPlan {query_plan}>
                       <RelOp NodeId="0" PhysicalOp="Table Scan" LogicalOp="Table Scan"
                              EstimateRows="{rows}" EstimatedTotalSubtreeCost="1" />
                       {extra}
                     </QueryPlan>
                   </StmtSimple>
                 </Statements></Batch></BatchSequence></ShowPlanXML>"#
        ))
        .unwrap()
        .remove(0)
    }

    // the grant is what was granted, else what was desired, else the serial desire: a wrong order or
    // a missing zero filter reports 0 KB for every estimated plan
    #[test]
    fn properties_are_read_from_the_places_the_server_puts_them() {
        let grant = |info: &str| statement_plan("", "", 1, info).properties.memory_grant_kb;
        assert_eq!(
            grant(
                r#"<MemoryGrantInfo GrantedMemory="512" DesiredMemory="900" SerialDesiredMemory="700" />"#
            ),
            Some(512)
        );
        assert_eq!(
            grant(
                r#"<MemoryGrantInfo GrantedMemory="0" DesiredMemory="900" SerialDesiredMemory="700" />"#
            ),
            Some(900)
        );
        assert_eq!(
            grant(r#"<MemoryGrantInfo GrantedMemory="0" SerialDesiredMemory="700" />"#),
            Some(700)
        );
        assert_eq!(grant(""), None);

        let plan = statement_plan(
            r#"CardinalityEstimationModelVersion="150""#,
            r#"DegreeOfParallelism="4""#,
            1,
            "",
        );
        assert_eq!(plan.properties.dop, Some(4));
        assert_eq!(plan.properties.ce_version, Some(150));
    }

    // every row of the property table must read its own value from the XML, not only cost and DOP
    #[test]
    fn parsed_properties_reach_the_property_table() {
        let left = statement_plan(
            r#"CardinalityEstimationModelVersion="120""#,
            r#"DegreeOfParallelism="1""#,
            1000,
            r#"<MemoryGrantInfo GrantedMemory="100" />"#,
        );
        let right = statement_plan(
            r#"CardinalityEstimationModelVersion="150""#,
            r#"DegreeOfParallelism="4""#,
            10,
            r#"<MemoryGrantInfo GrantedMemory="200" />"#,
        );
        let diff = diff_plans(&left, &right);
        let row = |name: &str| diff.properties.iter().find(|row| row.name == name).unwrap();
        assert_eq!(
            (
                row("Estimated rows").left.as_str(),
                row("Estimated rows").right.as_str()
            ),
            ("1000", "10")
        );
        assert_eq!(row("Memory grant (KB)").right, "200");
        assert_eq!(row("Degree of parallelism").right, "4");
        assert_eq!(row("Cardinality estimator").left, "120");
        assert!(!row("Cost").differs);
        assert_eq!(diff.properties.iter().filter(|row| row.differs).count(), 4);
        assert!(
            !diff_plans(&left, &left)
                .properties
                .iter()
                .any(|row| row.differs)
        );
    }

    // the same operator on another table, or with another warning, is a different plan
    #[test]
    fn a_changed_object_or_warning_marks_the_pair() {
        let base = estimated_plan();
        let mut other_table = base.clone();
        other_table.roots[0].object = Some("[example].[dbo].[invoices]".to_owned());
        let mut warned = base.clone();
        warned.roots[0].warnings.push("SpillToTempDb".to_owned());

        let marked = |other: &Plan| {
            diff_plans(&base, other)
                .operators
                .iter()
                .filter(|row| row.differs)
                .count()
        };
        assert_eq!(marked(&other_table), 1);
        assert_eq!(marked(&warned), 1);
    }
}
