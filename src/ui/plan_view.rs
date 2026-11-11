//! Drawing an execution plan tree.

use crate::model::plan::{MissingIndex, OperatorRow, Plan, PlanDiff, PlanNode, diff_plans};
use crate::ui::icons;

/// An actual row count this far above or below the estimate is drawn in red.
const ROWS_OFF_BY: f64 = 10.0;

/// A node costing at least this share of its statement is drawn strong.
const EXPENSIVE: f32 = 0.25;

/// The colour of an actual row count that is far off the estimate.
const ROWS_OFF: egui::Color32 = egui::Color32::from_rgb(210, 0, 0);

/// Share of the plan's total cost spent in this node itself, 0..=1.
pub fn cost_share(node: &PlanNode, total: f64) -> f32 {
    if total <= 0.0 {
        return 0.0;
    }
    (node.own_cost / total).clamp(0.0, 1.0) as f32
}

/// Draws one statement's plan: its text in one line, the whole of it on hover, then the operator
/// tree with every branch open.
pub fn show_plan(ui: &mut egui::Ui, plan: &Plan) {
    let first_line = plan.statement.lines().next().unwrap_or_default();
    ui.label(egui::RichText::new(first_line).monospace())
        .on_hover_text(&plan.statement);
    for hint in &plan.missing_indexes {
        show_missing_index(ui, hint);
    }
    let key = ui.scope_id().with(("plan-selection", &plan.statement));
    let mut selected = ui.data(|data| data.get_temp::<usize>(key));
    let findings = findings(&plan.roots);
    let clicked = show_findings(ui, &findings, selected);
    if let Some(index) = clicked {
        selected = Some(index);
        ui.data_mut(|data| data.insert_temp(key, index));
    }
    let mut index = 0;
    for root in &plan.roots {
        let view = View {
            total: plan.total_cost,
            selected,
            scroll_to: clicked,
        };
        show_node(ui, root, index, &view);
        index += size(root);
    }
}

/// Text of the line above a comparison whose plans agree everywhere.
pub const NO_DIFFERENCES: &str = "No differences";

/// Marks an operator pair that differs.
pub const DIFFERS: &str = "≠";

/// Draws two plans side by side: the property table, then the operators of both trees in pairs,
/// differing pairs marked and in the warning colour. Plans that agree say so instead.
pub fn show_compare(ui: &mut egui::Ui, left: &Plan, right: &Plan, names: [&str; 2]) {
    let diff = diff_plans(left, right);
    if diff.is_identical() {
        ui.label(NO_DIFFERENCES);
    }
    show_properties(ui, &diff, names);
    ui.separator();
    egui::Grid::new(ui.scope_id().with("compare-operators"))
        .striped(true)
        .show(ui, |ui| {
            ui.label("");
            ui.strong(names[0]);
            ui.strong(names[1]);
            ui.end_row();
            for row in &diff.operators {
                show_pair(ui, row);
            }
        });
}

/// The property table of a comparison: one line per property, a differing one in the warning colour.
fn show_properties(ui: &mut egui::Ui, diff: &PlanDiff<'_>, names: [&str; 2]) {
    let warn = ui.visuals().warn_fg_color;
    egui::Grid::new(ui.scope_id().with("compare-properties"))
        .striped(true)
        .show(ui, |ui| {
            ui.label("");
            ui.strong(names[0]);
            ui.strong(names[1]);
            ui.end_row();
            for property in &diff.properties {
                ui.label(property.name);
                for value in [&property.left, &property.right] {
                    let text = egui::RichText::new(value);
                    ui.label(if property.differs {
                        text.color(warn).strong()
                    } else {
                        text
                    });
                }
                ui.end_row();
            }
        });
}

/// One line of the operator grid: the mark, then the operator of each plan.
fn show_pair(ui: &mut egui::Ui, row: &OperatorRow<'_>) {
    let warn = ui.visuals().warn_fg_color;
    ui.label(if row.differs {
        egui::RichText::new(DIFFERS).color(warn).strong()
    } else {
        egui::RichText::new("")
    });
    for side in [row.left, row.right] {
        let text = side.map_or_else(
            || "—".to_owned(),
            |node| {
                let object = node.object.as_deref().unwrap_or_default();
                let indent = "    ".repeat(row.depth);
                format!(
                    "{indent}{} {object} · est {} rows · cost {:.4}",
                    node.physical_op,
                    rows(node.estimated_rows),
                    node.subtree_cost
                )
            },
        );
        let text = egui::RichText::new(text).monospace();
        ui.label(if row.differs { text.color(warn) } else { text });
    }
    ui.end_row();
}

/// One thing wrong with one operator, for the list above the tree.
struct Finding {
    /// Position of the operator in a depth-first walk of the tree.
    index: usize,
    /// The warning's name, or the skew in words.
    what: String,
    /// The operator it sits on.
    operator: String,
}

/// The findings of every operator, numbering operators depth first across the roots.
fn findings(roots: &[PlanNode]) -> Vec<Finding> {
    fn walk(node: &PlanNode, next: &mut usize, findings: &mut Vec<Finding>) {
        let index = *next;
        *next += 1;
        let operator = match &node.object {
            Some(object) => format!("{} on {object}", node.physical_op),
            None => node.physical_op.clone(),
        };
        let skew = node
            .actual_rows
            .and_then(|actual| skew(node.estimated_rows, actual));
        for what in node.warnings.iter().cloned().chain(skew.map(skew_text)) {
            findings.push(Finding {
                index,
                what,
                operator: operator.clone(),
            });
        }
        for child in &node.children {
            walk(child, next, findings);
        }
    }
    let mut found = Vec::new();
    let mut next = 0;
    for root in roots {
        walk(root, &mut next, &mut found);
    }
    found
}

/// The list of findings, one clickable line each; returns the operator index that was clicked.
fn show_findings(
    ui: &mut egui::Ui,
    findings: &[Finding],
    selected: Option<usize>,
) -> Option<usize> {
    if findings.is_empty() {
        return None;
    }
    let mut clicked = None;
    egui::Frame::group(ui.style()).show(ui, |ui| {
        for finding in findings {
            let text = format!("{} {} — {}", icons::WARNING, finding.what, finding.operator);
            if ui
                .selectable_label(selected == Some(finding.index), text)
                .clicked()
            {
                clicked = Some(finding.index);
            }
        }
    });
    clicked
}

/// A banner with the optimiser's estimated gain and the `CREATE INDEX` it asks for; the button copies
/// the statement and nothing runs it.
fn show_missing_index(ui: &mut egui::Ui, hint: &MissingIndex) {
    let ddl = hint.ddl();
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!(
                "{} Missing index, estimated impact {:.1}%",
                icons::WARNING,
                hint.impact
            ));
            if ui.button(format!("{} Copy", icons::COPY)).clicked() {
                ui.ctx().copy_text(ddl.clone());
            }
        });
        ui.label(egui::RichText::new(&ddl).monospace());
    });
}

/// What every operator of one statement needs to draw itself.
struct View {
    /// Total cost of the statement.
    total: f64,
    /// The operator the user picked, by depth-first position.
    selected: Option<usize>,
    /// The operator to bring into view in this frame: set only on the frame of the click.
    scroll_to: Option<usize>,
}

/// The number of operators in `node` and below.
fn size(node: &PlanNode) -> usize {
    1 + node.children.iter().map(size).sum::<usize>()
}

/// Draws the operator at depth-first position `index`: its line, the share of the cost it spent
/// itself, then the operators below it.
fn show_node(ui: &mut egui::Ui, node: &PlanNode, index: usize, view: &View) {
    let share = cost_share(node, view.total);
    let is_selected = view.selected == Some(index);
    let fill = if is_selected {
        ui.visuals().selection.bg_fill
    } else {
        egui::Color32::TRANSPARENT
    };
    let response = egui::Frame::new().fill(fill).show(ui, |ui| {
        egui::CollapsingHeader::new(operator_line(ui, node, share))
            .id_salt(index)
            .default_open(true)
            .show(ui, |ui| {
                ui.add(egui::ProgressBar::new(share).text(percent(share)));
                let mut child_index = index + 1;
                for child in &node.children {
                    show_node(ui, child, child_index, view);
                    child_index += size(child);
                }
            });
    });
    if view.scroll_to == Some(index) {
        response.response.scroll_to_me(None);
    }
}

/// The operator's line: op, logical op in weak text when it differs, object, rows, warnings.
fn operator_line(ui: &egui::Ui, node: &PlanNode, share: f32) -> egui::text::LayoutJob {
    let style = ui.style();
    let body = egui::TextStyle::Body.resolve(style);
    let monospace = egui::TextStyle::Monospace.resolve(style);
    let normal = if share >= EXPENSIVE {
        style.visuals.strong_text_color()
    } else {
        style.visuals.text_color()
    };
    let weak = style.visuals.weak_text_color();

    let mut job = egui::text::LayoutJob::default();
    job.append(&node.physical_op, 0.0, text_format(&body, normal));
    if node.logical_op != node.physical_op {
        job.append(
            &format!(" {}", node.logical_op),
            0.0,
            text_format(&body, weak),
        );
    }
    if let Some(object) = &node.object {
        job.append(&format!("  {object}"), 0.0, text_format(&monospace, normal));
    }
    let est_rows = rows(node.estimated_rows);
    job.append(
        &format!("  est {est_rows} rows"),
        0.0,
        text_format(&body, normal),
    );
    if let Some(actual) = node.actual_rows {
        let color = if rows_are_off(node.estimated_rows, actual) {
            ROWS_OFF
        } else {
            normal
        };
        job.append(
            &format!("  actual {actual} rows"),
            0.0,
            text_format(&body, color),
        );
    }
    for warning in &node.warnings {
        job.append(
            &format!("  {} {warning}", icons::WARNING),
            0.0,
            text_format(&body, normal),
        );
    }
    if let Some(factor) = node
        .actual_rows
        .and_then(|actual| skew(node.estimated_rows, actual))
    {
        job.append(
            &format!("  {} {}", icons::WARNING, skew_text(factor)),
            0.0,
            text_format(&body, ROWS_OFF),
        );
    }
    job
}

/// A run of text of the operator line.
fn text_format(font_id: &egui::FontId, color: egui::Color32) -> egui::TextFormat {
    egui::TextFormat {
        font_id: font_id.clone(),
        color,
        ..Default::default()
    }
}

/// Whether the operator produced more than ten times the estimate, or fewer than a tenth of it.
fn rows_are_off(estimated: f64, actual: u64) -> bool {
    let actual = actual as f64;
    actual > estimated * ROWS_OFF_BY || actual < estimated / ROWS_OFF_BY
}

/// How many times the actual rows differ from the estimate, when `rows_are_off`; infinite when
/// one side is zero.
fn skew(estimated: f64, actual: u64) -> Option<f64> {
    if !rows_are_off(estimated, actual) {
        return None;
    }
    let actual = actual as f64;
    let (high, low) = if actual > estimated {
        (actual, estimated)
    } else {
        (estimated, actual)
    };
    Some(if low > 0.0 { high / low } else { f64::INFINITY })
}

/// The skew as a finding: `estimate off 100×`, or `estimate off, one side is zero rows` for an infinite one.
fn skew_text(factor: f64) -> String {
    if factor.is_finite() {
        format!("estimate off {factor:.0}×")
    } else {
        "estimate off, one side is zero rows".to_owned()
    }
}

/// A row count: one decimal while it is small, whole from ten up.
fn rows(count: f64) -> String {
    if count < 10.0 {
        format!("{count:.1}")
    } else {
        format!("{count:.0}")
    }
}

/// A cost share as a whole percentage.
fn percent(share: f32) -> String {
    format!("{:.0}%", share * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An operator with everything the plan view ignores left out.
    fn operator(op: &str) -> PlanNode {
        PlanNode {
            physical_op: op.to_owned(),
            logical_op: op.to_owned(),
            object: None,
            estimated_rows: 100.0,
            actual_rows: None,
            subtree_cost: 0.0,
            own_cost: 0.0,
            warnings: Vec::new(),
            children: Vec::new(),
        }
    }

    /// A statement of these operators over ten units of cost, written on two lines.
    fn plan(roots: Vec<PlanNode>) -> Plan {
        Plan {
            statement: "SELECT id, total\nFROM dbo.orders".to_owned(),
            total_cost: 10.0,
            roots,
            missing_indexes: Vec::new(),
            properties: Default::default(),
        }
    }

    /// A hint on `dbo.orders` with these key columns.
    fn hint(impact: f64, equality: &str) -> MissingIndex {
        MissingIndex {
            impact,
            table: "[dbo].[orders]".to_owned(),
            equality: vec![equality.to_owned()],
            inequality: Vec::new(),
            include: Vec::new(),
        }
    }

    /// A context that draws in the dark theme, so the tests can name the colours they expect, and
    /// shows a hover as soon as the pointer rests on the widget.
    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.theme_preference = egui::ThemePreference::Dark);
        ctx.global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
        ctx
    }

    /// One frame of the plan view as the shapes it painted.
    fn paint(
        ctx: &egui::Context,
        plan: &Plan,
        events: &[egui::Event],
    ) -> Vec<egui::epaint::ClippedShape> {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(800.0, 600.0),
                )),
                events: events.to_vec(),
                ..Default::default()
            },
            |ui| show_plan(ui, plan),
        );
        output.textures_delta.clear();
        output.shapes
    }

    /// One frame of the plan view: every run of text it drew, its format and where it was drawn.
    fn frame(
        ctx: &egui::Context,
        plan: &Plan,
        events: &[egui::Event],
    ) -> Vec<(String, egui::TextFormat, egui::Rect)> {
        paint(ctx, plan, events)
            .iter()
            .flat_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => text
                    .galley
                    .job
                    .sections
                    .iter()
                    .map(|section| {
                        let job = &text.galley.job;
                        let run = job.text[section.byte_range.start.0..section.byte_range.end.0]
                            .to_owned();
                        let rect = text.galley.rect.translate(text.pos.to_vec2());
                        (run, section.format.clone(), rect)
                    })
                    .collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// A press and release of the primary button at `pos`, with the pointer moved there first.
    fn click(ctx: &egui::Context, plan: &Plan, pos: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            paint(ctx, plan, &events);
        }
    }

    /// The format the view drew `text` in.
    fn format_of(drawn: &[(String, egui::TextFormat, egui::Rect)], text: &str) -> egui::TextFormat {
        drawn
            .iter()
            .find(|(drawn, _, _)| drawn.contains(text))
            .unwrap_or_else(|| panic!("{text} is not drawn: {drawn:?}"))
            .1
            .clone()
    }

    // a node costing more than the statement, or less than nothing, would fill a bar past full or
    // run it backwards
    #[test]
    fn cost_share_stays_within_the_whole_statement() {
        let mut node = operator("Table Scan");
        node.own_cost = 20.0;
        assert_eq!(cost_share(&node, 10.0), 1.0, "above the total");
        node.own_cost = -3.0;
        assert_eq!(cost_share(&node, 10.0), 0.0, "below zero");
    }

    // a statement the optimiser costed at nothing has no total to divide by
    #[test]
    fn cost_share_of_a_statement_without_cost_is_zero() {
        let mut node = operator("Table Scan");
        node.own_cost = 5.0;
        assert_eq!(cost_share(&node, 0.0), 0.0);
    }

    // the statement can run over many lines: the view has to name it without pushing the tree down,
    // and the whole text has to be reachable without leaving the view
    #[test]
    fn the_statement_shows_its_first_line_and_hovers_the_whole() {
        let ctx = context();
        let plan = plan(vec![operator("Clustered Index Scan")]);
        let drawn = frame(&ctx, &plan, &[]);
        assert!(drawn.iter().any(|(text, _, _)| text == "SELECT id, total"));
        assert!(
            !drawn
                .iter()
                .any(|(text, _, _)| text.contains("FROM dbo.orders")),
            "the whole statement inline: {drawn:?}"
        );

        let anchor = drawn
            .iter()
            .find(|(text, _, _)| text == "SELECT id, total")
            .expect("the statement line")
            .2
            .center();
        let hover = [egui::Event::PointerMoved(anchor)];
        frame(&ctx, &plan, &hover);
        let hovered = frame(&ctx, &plan, &hover);
        assert!(
            hovered
                .iter()
                .any(|(text, _, _)| text.contains("FROM dbo.orders")),
            "no hover: {hovered:?}"
        );
    }

    // the tree is the point of the view: a root that opens collapsed hides every operator below it
    #[test]
    fn every_branch_starts_open() {
        let mut root = operator("Hash Match");
        let mut child = operator("Clustered Index Scan");
        child.object = Some("[example].[dbo].[orders]".to_owned());
        root.children.push(child);
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![root]), &[]);
        assert!(
            drawn
                .iter()
                .any(|(text, _, _)| text.contains("[example].[dbo].[orders]")),
            "{drawn:?}"
        );
    }

    // the logical op only adds something when the optimiser named the operator differently; drawn
    // like the op itself it reads as a second operator
    #[test]
    fn the_logical_op_is_weak_and_only_when_it_differs() {
        let mut join = operator("Hash Match");
        join.logical_op = "Inner Join".to_owned();
        let mut scan = operator("Table Scan");
        scan.logical_op = "Table Scan".to_owned();
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![join, scan]), &[]);
        let style = ctx.style_of(egui::Theme::Dark);
        assert_eq!(
            format_of(&drawn, "Inner Join").color,
            style.visuals.weak_text_color()
        );
        assert!(
            !drawn
                .iter()
                .any(|(text, _, _)| text.contains("Table Scan  Table Scan")),
            "the logical op repeated: {drawn:?}"
        );
    }

    // rows far off the estimate are what to fix, so they have to stand out; rows near it do not
    #[test]
    fn rows_far_off_the_estimate_are_red() {
        let mut more = operator("Table Scan");
        more.estimated_rows = 10.0;
        more.actual_rows = Some(1000);
        let mut fewer = operator("Index Seek");
        fewer.estimated_rows = 1000.0;
        fewer.actual_rows = Some(1);
        let mut near = operator("Clustered Index Scan");
        near.estimated_rows = 100.0;
        near.actual_rows = Some(500);
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![more, fewer, near]), &[]);
        for text in ["actual 1000 rows", "actual 1 rows"] {
            assert_eq!(format_of(&drawn, text).color, ROWS_OFF, "{text}");
        }
        assert_ne!(format_of(&drawn, "actual 500 rows").color, ROWS_OFF);
    }

    // the bar for red is strict: exactly ten times, or exactly a tenth, is still an estimate worth
    // accepting, and only the step past it is worth shouting about
    #[test]
    fn rows_are_red_only_past_ten_times_the_estimate() {
        let mut ten_times = operator("Table Scan");
        ten_times.estimated_rows = 10.0;
        ten_times.actual_rows = Some(100);
        let mut past_ten_times = operator("Index Seek");
        past_ten_times.estimated_rows = 20.0;
        past_ten_times.actual_rows = Some(201);
        let mut a_tenth = operator("Clustered Index Scan");
        a_tenth.estimated_rows = 900.0;
        a_tenth.actual_rows = Some(90);
        let mut below_a_tenth = operator("Key Lookup");
        below_a_tenth.estimated_rows = 700.0;
        below_a_tenth.actual_rows = Some(69);
        let ctx = context();
        let drawn = frame(
            &ctx,
            &plan(vec![ten_times, past_ten_times, a_tenth, below_a_tenth]),
            &[],
        );
        for text in ["actual 100 rows", "actual 90 rows"] {
            assert_ne!(format_of(&drawn, text).color, ROWS_OFF, "{text}");
        }
        for text in ["actual 201 rows", "actual 69 rows"] {
            assert_eq!(format_of(&drawn, text).color, ROWS_OFF, "{text}");
        }
    }

    // the optimiser can expect no rows at all: rows that came out of nothing are the worst estimate
    // there is, and no rows out of nothing is right
    #[test]
    fn rows_out_of_an_estimate_of_none_are_red() {
        let mut some = operator("Table Scan");
        some.estimated_rows = 0.0;
        some.actual_rows = Some(5);
        let mut none = operator("Index Seek");
        none.estimated_rows = 0.0;
        none.actual_rows = Some(0);
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![some, none]), &[]);
        assert_eq!(format_of(&drawn, "actual 5 rows").color, ROWS_OFF);
        assert_ne!(format_of(&drawn, "actual 0 rows").color, ROWS_OFF);
    }

    // the estimate is a count the user compares against the object: a fraction of a row stays a
    // fraction, and a large one is not drawn with a pointless .0
    #[test]
    fn the_estimate_keeps_its_fraction_only_when_it_is_small() {
        let mut small = operator("Table Scan");
        small.estimated_rows = 5.0;
        let mut large = operator("Index Seek");
        large.estimated_rows = 100.0;
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![small, large]), &[]);
        assert!(
            drawn
                .iter()
                .any(|(text, _, _)| text.contains("est 5.0 rows")),
            "{drawn:?}"
        );
        assert!(
            drawn
                .iter()
                .any(|(text, _, _)| text.contains("est 100 rows")),
            "{drawn:?}"
        );
    }

    // an estimated plan measured nothing: an "actual" line would read as a measured zero
    #[test]
    fn an_estimated_plan_shows_no_actual_rows() {
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![operator("Table Scan")]), &[]);
        assert!(
            !drawn.iter().any(|(text, _, _)| text.contains("actual")),
            "{drawn:?}"
        );
    }

    // the bar is the node's own share of the statement, so it has to say that share in percent
    #[test]
    fn the_bar_shows_the_cost_share_in_percent() {
        let mut node = operator("Table Scan");
        node.own_cost = 2.5;
        assert_eq!(cost_share(&node, 10.0), 0.25);
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![node]), &[]);
        assert!(drawn.iter().any(|(text, _, _)| text == "25%"), "{drawn:?}");
    }

    // a node costing a quarter of the statement or more is the one to fix, so it stands out; one
    // point below that threshold does not
    #[test]
    fn an_expensive_node_is_drawn_strong() {
        let mut expensive = operator("Table Scan");
        expensive.own_cost = 2.5;
        let mut cheap = operator("Clustered Index Scan");
        cheap.own_cost = 2.4;
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![expensive, cheap]), &[]);
        let style = ctx.style_of(egui::Theme::Dark);
        assert_eq!(
            format_of(&drawn, "Table Scan").color,
            style.visuals.strong_text_color(),
            "25% of the cost"
        );
        assert_eq!(
            format_of(&drawn, "Clustered Index Scan").color,
            style.visuals.text_color(),
            "24% of the cost"
        );
    }

    // the sign says something is wrong with this operator; without the name the user cannot look it up
    #[test]
    fn warnings_are_marked_and_named() {
        let mut node = operator("Hash Match");
        node.warnings = vec![
            "NoJoinPredicate".to_owned(),
            "PlanAffectingConvert".to_owned(),
        ];
        let ctx = context();
        let drawn = frame(&ctx, &plan(vec![node]), &[]);
        assert!(
            drawn
                .iter()
                .any(|(text, _, _)| text.contains(&format!("{} NoJoinPredicate", icons::WARNING))),
            "{drawn:?}"
        );
        assert!(
            drawn.iter().any(|(text, _, _)| {
                text.contains(&format!("{} PlanAffectingConvert", icons::WARNING))
            }),
            "{drawn:?}"
        );
    }

    // the banner is the whole feature: a hinted plan must show every hint with its impact and DDL, an
    // unhinted plan nothing
    #[test]
    fn every_hint_is_listed_with_impact_and_ddl_and_none_without() {
        let ctx = context();
        let mut hinted = plan(vec![operator("Table Scan")]);
        hinted.missing_indexes = vec![hint(85.5, "[customer_id]"), hint(12.0, "[status]")];
        let drawn = frame(&ctx, &hinted, &[]);
        for text in [
            "estimated impact 85.5%",
            "estimated impact 12.0%",
            "([customer_id])",
            "([status])",
        ] {
            assert!(
                drawn.iter().any(|(run, _, _)| run.contains(text)),
                "{text}: {drawn:?}"
            );
        }
        let plain = frame(&ctx, &plan(vec![operator("Table Scan")]), &[]);
        assert!(
            !plain
                .iter()
                .any(|(run, _, _)| run.contains("Missing index")),
            "{plain:?}"
        );
    }

    // the button must put the DDL on the clipboard, and only there
    #[test]
    fn the_copy_button_copies_the_ddl() {
        let ctx = context();
        let mut hinted = plan(Vec::new());
        hinted.missing_indexes = vec![hint(50.0, "[customer_id]")];
        let drawn = frame(&ctx, &hinted, &[]);
        let button = drawn
            .iter()
            .find(|(run, _, _)| run.contains("Copy"))
            .expect("copy button")
            .2
            .center();
        let click = |pressed| egui::Event::PointerButton {
            pos: button,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied = String::new();
        for events in [
            vec![egui::Event::PointerMoved(button)],
            vec![click(true)],
            vec![click(false)],
        ] {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(800.0, 600.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| show_plan(ui, &hinted),
            );
            copied.push_str(
                &output
                    .platform_output
                    .commands
                    .iter()
                    .filter_map(|command| match command {
                        egui::OutputCommand::CopyText(text) => Some(text.as_str()),
                        _ => None,
                    })
                    .collect::<String>(),
            );
        }
        assert_eq!(copied, hinted.missing_indexes[0].ddl());
    }

    /// An actual plan as the server returns it for `WHERE varchar_col = N'x'`: the scan carries a
    /// `PlanAffectingConvert`.
    const IMPLICIT_CONVERT: &str = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.6">
  <BatchSequence><Batch><Statements>
    <StmtSimple StatementText="SELECT * FROM dbo.t WHERE varchar_col = N'x'" StatementSubTreeCost="1">
      <QueryPlan>
        <Warnings>
          <PlanAffectingConvert ConvertIssue="Seek Plan" Expression="CONVERT_IMPLICIT(nvarchar(4000),[t].[varchar_col],0)=[@1]" />
        </Warnings>
        <RelOp NodeId="0" PhysicalOp="Table Scan" LogicalOp="Table Scan" EstimateRows="1" EstimatedTotalSubtreeCost="1">
          <Object Database="[example]" Schema="[dbo]" Table="[t]" />
        </RelOp>
      </QueryPlan>
    </StmtSimple>
  </Statements></Batch></BatchSequence>
</ShowPlanXML>"#;

    // the implicit conversion is why the seek became a scan: the list has to name it and the operator
    // it sits on
    #[test]
    fn the_conversion_warning_is_listed_with_its_operator() {
        let plans = crate::model::plan::parse_showplan(IMPLICIT_CONVERT).expect("fixture parses");
        let drawn = frame(&context(), &plans[0], &[]);
        let listed = format!(
            "{} PlanAffectingConvert — Table Scan on [example].[dbo].[t]",
            icons::WARNING
        );
        assert!(drawn.iter().any(|(run, _, _)| *run == listed), "{drawn:?}");
    }

    // a list that cannot lead to the operator is no better than the tree alone: a click selects the
    // operator it names and no other
    #[test]
    fn clicking_a_listed_warning_selects_its_operator() {
        let mut scan = operator("Table Scan");
        scan.warnings = vec!["SpillToTempDb".to_owned()];
        let mut join = operator("Hash Match");
        join.warnings = vec!["NoJoinPredicate".to_owned()];
        let plan = plan(vec![scan, join]);
        let ctx = context();
        let fill = ctx.style_of(egui::Theme::Dark).visuals.selection.bg_fill;
        let filled = |ctx: &egui::Context| -> Vec<egui::Rect> {
            paint(ctx, &plan, &[])
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
                    _ => None,
                })
                .collect()
        };
        let drawn = frame(&ctx, &plan, &[]);
        let before = filled(&ctx);
        for name in ["Table Scan", "Hash Match"] {
            let rect = drawn
                .iter()
                .find(|(run, _, _)| run.starts_with(name))
                .expect(name)
                .2;
            assert!(
                !before.iter().any(|fill| fill.contains_rect(rect)),
                "{name} selected before any click"
            );
        }

        let entry = drawn
            .iter()
            .find(|(run, _, _)| run.contains("NoJoinPredicate —"))
            .expect("list entry")
            .2
            .center();
        click(&ctx, &plan, entry);

        let drawn = frame(&ctx, &plan, &[]);
        let line = |name: &str| {
            drawn
                .iter()
                .find(|(run, _, _)| run.starts_with(name))
                .unwrap_or_else(|| panic!("{name} not drawn: {drawn:?}"))
                .2
        };
        let filled = filled(&ctx);
        assert!(
            filled
                .iter()
                .any(|rect| rect.contains_rect(line("Hash Match"))),
            "the join is not selected: {filled:?}"
        );
        assert!(
            !filled
                .iter()
                .any(|rect| rect.intersects(line("Table Scan"))),
            "the scan is selected too: {filled:?}"
        );
    }

    // an estimated plan has no actual rows to compare, so a flag there would be invented
    #[test]
    fn skew_is_flagged_on_actual_plans_only() {
        let mut estimated = operator("Table Scan");
        estimated.estimated_rows = 10.0;
        let mut actual = operator("Index Seek");
        actual.estimated_rows = 10.0;
        actual.actual_rows = Some(1000);
        let ctx = context();

        let drawn = frame(&ctx, &plan(vec![estimated]), &[]);
        assert!(
            !drawn.iter().any(|(run, _, _)| run.contains("estimate off")),
            "{drawn:?}"
        );

        let drawn = frame(&ctx, &plan(vec![actual]), &[]);
        let listed = format!("{} estimate off 100× — Index Seek", icons::WARNING);
        assert!(drawn.iter().any(|(run, _, _)| *run == listed), "{drawn:?}");
    }

    // the factor is the bigger over the smaller whichever way the estimate missed, a zero side has
    // no factor, and exactly ten times is still an estimate worth accepting
    #[test]
    fn skew_is_a_rounded_factor_either_way_and_never_at_exactly_ten_times() {
        let operator_with = |op: &str, estimated: f64, actual: u64| {
            let mut node = operator(op);
            node.estimated_rows = estimated;
            node.actual_rows = Some(actual);
            node
        };
        let plan = plan(vec![
            operator_with("Index Seek", 1000.0, 10),
            operator_with("Table Scan", 3.0, 100),
            operator_with("Key Lookup", 0.0, 5),
            operator_with("Hash Match", 10.0, 100),
        ]);
        let drawn = frame(&context(), &plan, &[]);
        let list = |text: &str| format!("{} {text}", icons::WARNING);
        for listed in [
            list("estimate off 100× — Index Seek"),
            list("estimate off 33× — Table Scan"),
            list("estimate off, one side is zero rows — Key Lookup"),
        ] {
            assert!(
                drawn.iter().any(|(run, _, _)| *run == listed),
                "{listed}: {drawn:?}"
            );
        }
        assert!(
            !drawn.iter().any(|(run, _, _)| run.contains("— Hash Match")),
            "{drawn:?}"
        );
    }

    // the list numbers operators on its own and the tree numbers them again: in a nested tree with
    // several roots a click must still land on the operator it names, not its parent or sibling
    #[test]
    fn clicking_a_warning_deep_in_the_tree_selects_exactly_that_operator() {
        let mut seek = operator("Index Seek");
        seek.warnings = vec!["SpillToTempDb".to_owned()];
        let mut loops = operator("Nested Loops");
        loops.children = vec![seek];
        let mut join = operator("Hash Match");
        join.children = vec![operator("Table Scan"), loops];
        let plan = plan(vec![operator("Sort"), join]);
        let ctx = context();
        let drawn = frame(&ctx, &plan, &[]);
        let entry = drawn
            .iter()
            .find(|(run, _, _)| run.contains("SpillToTempDb —"))
            .expect("list entry")
            .2
            .center();
        click(&ctx, &plan, entry);

        let fill = ctx.style_of(egui::Theme::Dark).visuals.selection.bg_fill;
        let filled: Vec<egui::Rect> = paint(&ctx, &plan, &[])
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
                _ => None,
            })
            .collect();
        let drawn = frame(&ctx, &plan, &[]);
        let selected = |name: &str| {
            let line = drawn
                .iter()
                .find(|(run, _, _)| run.starts_with(name))
                .unwrap_or_else(|| panic!("{name} not drawn: {drawn:?}"))
                .2;
            filled.iter().any(|rect| rect.contains_rect(line))
        };
        assert!(selected("Index Seek"), "{filled:?}");
        for other in ["Sort", "Hash Match", "Table Scan", "Nested Loops"] {
            assert!(!selected(other), "{other} selected too: {filled:?}");
        }
    }
}
