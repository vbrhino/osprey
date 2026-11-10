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

/// One statement of a showplan document: its text and the operator tree the optimiser chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// The statement as it was sent.
    pub statement: String,
    /// Total cost of this statement's plan.
    pub total_cost: f64,
    /// The operators at the top of the tree.
    pub roots: Vec<PlanNode>,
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
        .map(|statement| Plan {
            statement: attribute(statement, "StatementText"),
            total_cost: number(statement, "StatementSubTreeCost"),
            roots: rel_ops(statement).into_iter().map(node).collect(),
        })
        .collect())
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

/// The element names under this operator's `Warnings` element, e.g. `NoJoinPredicate`.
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

    /// Estimated plan: a hash join of two scans, one warning, one scan without an index.
    const ESTIMATED: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.6" Build="16.0.4015.1">
  <BatchSequence>
    <Batch>
      <Statements>
        <StmtSimple StatementText="SELECT * FROM dbo.orders AS o JOIN dbo.customers AS c ON c.id = o.customer_id"
                    StatementSubTreeCost="2.5" StatementEstRows="128" StatementOptmLevel="FULL" Retries="0">
          <QueryPlan DegreeOfParallelism="0" CachedPlanSize="24" CompileTime="4">
            <RelOp NodeId="0" PhysicalOp="Hash Match" LogicalOp="Inner Join" EstimateRows="128"
                   EstimateCPU="0.5" AvgRowSize="80" EstimatedTotalSubtreeCost="2.5" Parallel="0">
              <OutputList />
              <Hash>
                <RelOp NodeId="1" PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                       EstimateRows="1000" EstimateCPU="1" EstimatedTotalSubtreeCost="1.5" Parallel="0">
                  <Object Database="[example]" Schema="[dbo]" Table="[orders]" Index="[PK_orders]" IndexKind="Clustered" />
                  <IndexScan Ordered="1" ScanDirection="FORWARD" Optimized="1" />
                </RelOp>
                <RelOp NodeId="2" PhysicalOp="Table Scan" LogicalOp="Table Scan"
                       EstimateRows="40" EstimateCPU="0.5" EstimatedTotalSubtreeCost="0.5" Parallel="0">
                  <Object Database="[example]" Schema="[dbo]" Table="[customers]" />
                  <TableScan Lookup="1" />
                </RelOp>
              </Hash>
              <Warnings>
                <NoJoinPredicate />
              </Warnings>
            </RelOp>
          </QueryPlan>
        </StmtSimple>
        <StmtSimple StatementText="SELECT DB_NAME()" StatementSubTreeCost="0.25" StatementEstRows="1"
                    StatementOptmLevel="TRIVIAL" Retries="0">
          <QueryPlan DegreeOfParallelism="0">
            <RelOp NodeId="0" PhysicalOp="Compute Scalar" LogicalOp="Compute Scalar"
                   EstimateRows="1" EstimateCPU="0.25" EstimatedTotalSubtreeCost="0.25" Parallel="0">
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
                   EstimateRows="1000" EstimatedTotalSubtreeCost="1.5" Parallel="1">
              <RunTimeInformation>
                <RunTimeCountersPerThread Thread="0" ActualRows="900" ActualEndOfScans="1" ActualExecutions="1" />
              </RunTimeInformation>
              <Parallelism>
                <RelOp NodeId="1" PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan"
                       EstimateRows="1000" EstimatedTotalSubtreeCost="1" Parallel="1">
                  <Object Database="[example]" Schema="[dbo]" Table="[orders]" Index="[PK_orders]" IndexKind="Clustered" />
                  <RunTimeInformation>
                    <RunTimeCountersPerThread Thread="0" ActualRows="600" ActualEndOfScans="1" ActualExecutions="1" />
                    <RunTimeCountersPerThread Thread="1" ActualRows="350" ActualEndOfScans="1" ActualExecutions="1" />
                  </RunTimeInformation>
                  <IndexScan Ordered="0" ScanDirection="FORWARD" Optimized="1" />
                </RelOp>
              </Parallelism>
            </RelOp>
          </QueryPlan>
        </StmtSimple>
      </Statements>
    </Batch>
  </BatchSequence>
</ShowPlanXML>"#;

    fn estimated_plan() -> Plan {
        parse_showplan(ESTIMATED).unwrap().remove(0)
    }

    fn actual_plan() -> Plan {
        parse_showplan(ACTUAL).unwrap().remove(0)
    }

    // a batch of two statements must yield two plans, each with its own text and total cost
    #[test]
    fn one_plan_per_statement_with_its_own_cost() {
        let plans = parse_showplan(ESTIMATED).unwrap();
        assert_eq!(plans.len(), 2);
        assert_eq!(
            plans[0].statement,
            "SELECT * FROM dbo.orders AS o JOIN dbo.customers AS c ON c.id = o.customer_id"
        );
        assert_eq!(plans[0].total_cost, 2.5);
        assert_eq!(plans[1].statement, "SELECT DB_NAME()");
        assert_eq!(plans[1].total_cost, 0.25);
    }

    // the scans sit inside the join's <Hash> element, so children are the nearest RelOp descendants
    #[test]
    fn children_are_the_nearest_relop_descendants() {
        let plan = estimated_plan();
        assert_eq!(plan.roots.len(), 1);
        let join = &plan.roots[0];
        assert_eq!(join.physical_op, "Hash Match");
        assert_eq!(join.logical_op, "Inner Join");
        assert_eq!(join.estimated_rows, 128.0);
        assert_eq!(join.children.len(), 2);
        assert_eq!(join.children[0].physical_op, "Clustered Index Scan");
        assert_eq!(join.children[1].physical_op, "Table Scan");
        assert!(join.children[0].children.is_empty());
    }

    // a leaf's own cost is its subtree cost; a parent's is what the children do not account for
    #[test]
    fn own_cost_is_the_subtree_cost_minus_the_children() {
        let join = &estimated_plan().roots[0];
        assert_eq!(join.subtree_cost, 2.5);
        assert_eq!(join.own_cost, 0.5);
        assert_eq!(join.children[0].own_cost, 1.5);
    }

    // the server can report children that together cost more than their parent: own cost stops at 0
    #[test]
    fn own_cost_never_goes_below_zero() {
        let xml = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
  <BatchSequence><Batch><Statements>
    <StmtSimple StatementText="SELECT 1" StatementSubTreeCost="1">
      <QueryPlan>
        <RelOp PhysicalOp="Nested Loops" LogicalOp="Inner Join" EstimatedTotalSubtreeCost="1">
          <NestedLoops>
            <RelOp PhysicalOp="Clustered Index Scan" LogicalOp="Clustered Index Scan" EstimatedTotalSubtreeCost="2" />
          </NestedLoops>
        </RelOp>
      </QueryPlan>
    </StmtSimple>
  </Statements></Batch></BatchSequence>
</ShowPlanXML>"#;
        let join = &parse_showplan(xml).unwrap().remove(0).roots[0];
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
            join.children[1].object.as_deref(),
            Some("[example].[dbo].[customers]")
        );
        assert_eq!(join.object, None);
    }

    // a parallel operator reports its rows per thread, so its rows are the sum over the threads
    #[test]
    fn actual_rows_sums_the_threads() {
        let gather = &actual_plan().roots[0];
        let scan = &gather.children[0];
        assert_eq!(scan.actual_rows, Some(950));
        assert_eq!(estimated_plan().roots[0].actual_rows, None);
    }

    // a parent has its own counters; counting the ones below it would double the rows
    #[test]
    fn actual_rows_ignores_the_counters_of_lower_operators() {
        assert_eq!(actual_plan().roots[0].actual_rows, Some(900));
    }

    // a warning is its element name, not an attribute or the text under Warnings
    #[test]
    fn warnings_are_the_child_element_names() {
        let join = &estimated_plan().roots[0];
        assert_eq!(join.warnings, ["NoJoinPredicate"]);
        assert!(join.children[0].warnings.is_empty());
    }

    // a plan written with a prefixed showplan namespace must parse like one with a default namespace
    #[test]
    fn elements_are_matched_by_local_name() {
        let xml = r#"<sp:ShowPlanXML xmlns:sp="http://schemas.microsoft.com/sqlserver/2004/07/showplan">
  <sp:BatchSequence><sp:Batch><sp:Statements>
    <sp:StmtSimple StatementText="SELECT 1" StatementSubTreeCost="0.5">
      <sp:QueryPlan>
        <sp:RelOp PhysicalOp="Compute Scalar" LogicalOp="Compute Scalar"
                  EstimateRows="1" EstimatedTotalSubtreeCost="0.5">
          <sp:ComputeScalar />
        </sp:RelOp>
      </sp:QueryPlan>
    </sp:StmtSimple>
  </sp:Statements></sp:Batch></sp:BatchSequence>
</sp:ShowPlanXML>"#;
        let plan = parse_showplan(xml).unwrap().remove(0);
        assert_eq!(plan.statement, "SELECT 1");
        assert_eq!(plan.roots[0].physical_op, "Compute Scalar");
    }

    // a truncated document must be an error, not an empty list of plans
    #[test]
    fn invalid_xml_is_an_error() {
        assert!(parse_showplan("<ShowPlanXML><Batch>").is_err());
    }
}
