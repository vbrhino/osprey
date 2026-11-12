//! Schema compare: which objects two databases hold alone or differently, and a line diff of each.

use std::collections::{HashMap, HashSet};

use crate::db::catalog::{ObjectKind, SchemaObject};

/// Longest stretch of changed lines two versions of an object are matched line by line over; a
/// longer one is shown as all removed and all added, which keeps a rewritten generated script from
/// taking the time of a quadratic match.
const MATCH_LIMIT: usize = 4_000_000;

/// How an object differs between the two sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The object exists on the left only.
    OnlyLeft,
    /// The object exists on the right only.
    OnlyRight,
    /// The object exists on both sides with a different text.
    Different,
}

/// One line of the diff of an object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffLine {
    /// A line both sides hold; the left one when whitespace is ignored.
    Same(String),
    /// A line only the left side holds.
    Removed(String),
    /// A line only the right side holds.
    Added(String),
}

/// An object the two sides do not agree on, with the diff of its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Schema the object belongs to.
    pub schema: String,
    /// Name of the object, as the left side names it where both hold it.
    pub name: String,
    /// Which kind of object this is.
    pub kind: ObjectKind,
    /// On which side the object is, or that both differ.
    pub change: Change,
    /// The lines of the diff, left to right in the order of the text.
    pub lines: Vec<DiffLine>,
}

/// The objects `left` and `right` do not agree on, ordered by schema and name. Objects pair up by
/// schema, name and kind, without regard to case. With `ignore_whitespace`, lines that differ in
/// white space only are the same line, and blank lines are left out of the diff.
pub fn compare(
    left: &[SchemaObject],
    right: &[SchemaObject],
    ignore_whitespace: bool,
) -> Vec<Difference> {
    let key = |object: &SchemaObject| {
        (
            object.schema.to_lowercase(),
            object.name.to_lowercase(),
            object.kind,
        )
    };
    let on_right: HashMap<_, _> = right.iter().map(|object| (key(object), object)).collect();
    let on_left: HashSet<_> = left.iter().map(key).collect();
    let mut found = Vec::new();

    for object in left {
        let lines = match on_right.get(&key(object)) {
            Some(other) => {
                let lines = diff(&object.text, &other.text, ignore_whitespace);
                if lines.iter().all(|line| matches!(line, DiffLine::Same(_))) {
                    continue;
                }
                (Change::Different, lines)
            }
            None => (
                Change::OnlyLeft,
                lines_of(&object.text, ignore_whitespace)
                    .into_iter()
                    .map(|line| DiffLine::Removed(line.text.to_owned()))
                    .collect(),
            ),
        };
        found.push(difference(object, lines.0, lines.1));
    }
    for object in right
        .iter()
        .filter(|object| !on_left.contains(&key(object)))
    {
        let lines = lines_of(&object.text, ignore_whitespace)
            .into_iter()
            .map(|line| DiffLine::Added(line.text.to_owned()))
            .collect();
        found.push(difference(object, Change::OnlyRight, lines));
    }
    found.sort_by_cached_key(|found| (found.schema.to_lowercase(), found.name.to_lowercase()));
    found
}

/// The difference of `object` with the given change and lines.
fn difference(object: &SchemaObject, change: Change, lines: Vec<DiffLine>) -> Difference {
    Difference {
        schema: object.schema.clone(),
        name: object.name.clone(),
        kind: object.kind,
        change,
        lines,
    }
}

/// A line of text with the form it is compared in.
struct Line<'a> {
    text: &'a str,
    key: String,
}

/// The lines of `text` in the form they are compared in.
fn lines_of(text: &str, ignore_whitespace: bool) -> Vec<Line<'_>> {
    text.lines()
        .map(|line| Line {
            text: line,
            key: if ignore_whitespace {
                line.split_whitespace().collect::<Vec<_>>().join(" ")
            } else {
                line.to_owned()
            },
        })
        .filter(|line| !(ignore_whitespace && line.key.is_empty()))
        .collect()
}

/// The line diff of two texts: the lines both hold, then what is removed and added where they part.
fn diff(left: &str, right: &str, ignore_whitespace: bool) -> Vec<DiffLine> {
    let left = lines_of(left, ignore_whitespace);
    let right = lines_of(right, ignore_whitespace);
    let head = left
        .iter()
        .zip(&right)
        .take_while(|(a, b)| a.key == b.key)
        .count();
    let tail = left[head..]
        .iter()
        .rev()
        .zip(right[head..].iter().rev())
        .take_while(|(a, b)| a.key == b.key)
        .count();
    let (left_mid, right_mid) = (
        &left[head..left.len() - tail],
        &right[head..right.len() - tail],
    );

    let same = |lines: &[Line<'_>]| {
        lines
            .iter()
            .map(|line| DiffLine::Same(line.text.to_owned()))
            .collect::<Vec<_>>()
    };
    let mut lines = same(&left[..head]);
    lines.extend(diff_middle(left_mid, right_mid));
    lines.extend(same(&left[left.len() - tail..]));
    lines
}

/// The diff of two stretches that share no first and no last line, by their longest common
/// subsequence of lines.
fn diff_middle(left: &[Line<'_>], right: &[Line<'_>]) -> Vec<DiffLine> {
    let removed = |line: &Line<'_>| DiffLine::Removed(line.text.to_owned());
    let added = |line: &Line<'_>| DiffLine::Added(line.text.to_owned());
    if left.len().saturating_mul(right.len()) > MATCH_LIMIT {
        return left
            .iter()
            .map(removed)
            .chain(right.iter().map(added))
            .collect();
    }

    let width = right.len() + 1;
    let mut common = vec![0_u32; (left.len() + 1) * width];
    for i in (0..left.len()).rev() {
        for j in (0..right.len()).rev() {
            common[i * width + j] = if left[i].key == right[j].key {
                common[(i + 1) * width + j + 1] + 1
            } else {
                common[(i + 1) * width + j].max(common[i * width + j + 1])
            };
        }
    }

    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while i < left.len() && j < right.len() {
        if left[i].key == right[j].key {
            lines.push(DiffLine::Same(left[i].text.to_owned()));
            i += 1;
            j += 1;
        } else if common[(i + 1) * width + j] >= common[i * width + j + 1] {
            lines.push(removed(&left[i]));
            i += 1;
        } else {
            lines.push(added(&right[j]));
            j += 1;
        }
    }
    lines.extend(left[i..].iter().map(removed));
    lines.extend(right[j..].iter().map(added));
    lines
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn object(schema: &str, name: &str, kind: ObjectKind, text: &str) -> SchemaObject {
        SchemaObject {
            schema: schema.to_owned(),
            name: name.to_owned(),
            kind,
            text: text.to_owned(),
        }
    }

    fn proc(name: &str, text: &str) -> SchemaObject {
        object("dbo", name, ObjectKind::Procedure, text)
    }

    // A proc changed on one side must list with the changed lines marked and the rest kept.
    #[test]
    fn a_changed_proc_lists_with_a_line_diff() {
        let left = [proc(
            "GetOrders",
            "CREATE PROC GetOrders\nAS\nSELECT * FROM orders\nORDER BY id",
        )];
        let right = [proc(
            "GetOrders",
            "CREATE PROC GetOrders\nAS\nSELECT id FROM orders\nORDER BY id",
        )];

        let found = compare(&left, &right, false);

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].change, Change::Different);
        assert_eq!(
            found[0].lines,
            [
                DiffLine::Same("CREATE PROC GetOrders".to_owned()),
                DiffLine::Same("AS".to_owned()),
                DiffLine::Removed("SELECT * FROM orders".to_owned()),
                DiffLine::Added("SELECT id FROM orders".to_owned()),
                DiffLine::Same("ORDER BY id".to_owned()),
            ]
        );
    }

    // A proc that was only re-indented must list unless white space is ignored, and then must not.
    #[test]
    fn whitespace_only_differences_list_only_when_not_ignored() {
        let left = [proc("P", "CREATE PROC P\nAS\n    SELECT 1\n\n")];
        let right = [proc("P", "CREATE PROC P\r\nAS\r\n\tSELECT   1\r\n")];

        assert_eq!(compare(&left, &right, false).len(), 1);
        assert!(compare(&left, &right, true).is_empty());
    }

    // Ignoring white space must still list a real change next to a re-indented line.
    #[test]
    fn a_real_change_survives_ignoring_whitespace() {
        let left = [proc("P", "AS\n  SELECT 1\n  SELECT 2")];
        let right = [proc("P", "AS\n\tSELECT 1\n\tSELECT 3")];

        let found = compare(&left, &right, true);

        assert_eq!(
            found[0].lines,
            [
                DiffLine::Same("AS".to_owned()),
                DiffLine::Same("  SELECT 1".to_owned()),
                DiffLine::Removed("  SELECT 2".to_owned()),
                DiffLine::Added("\tSELECT 3".to_owned()),
            ]
        );
    }

    // A changed column type must show as the removed and the added column line of its table.
    #[test]
    fn a_column_type_change_shows_in_the_table() {
        let left = [object(
            "dbo",
            "orders",
            ObjectKind::Table,
            "[id] INT NOT NULL\n[total] DECIMAL(10,2) NOT NULL",
        )];
        let right = [object(
            "dbo",
            "orders",
            ObjectKind::Table,
            "[id] BIGINT NOT NULL\n[total] DECIMAL(10,2) NOT NULL",
        )];

        let found = compare(&left, &right, true);

        assert_eq!(found[0].kind, ObjectKind::Table);
        assert_eq!(
            found[0].lines,
            [
                DiffLine::Removed("[id] INT NOT NULL".to_owned()),
                DiffLine::Added("[id] BIGINT NOT NULL".to_owned()),
                DiffLine::Same("[total] DECIMAL(10,2) NOT NULL".to_owned()),
            ]
        );
    }

    // Objects on one side only must list under their side, case-insensitively paired, in name order.
    #[test]
    fn objects_on_one_side_list_in_order_and_pair_without_case() {
        let left = [proc("Zed", "a"), proc("Shared", "x"), proc("Alpha", "b")];
        let right = [proc("SHARED", "x"), proc("Mid", "c")];

        let found = compare(&left, &right, false);

        let seen: Vec<_> = found.iter().map(|f| (f.name.as_str(), f.change)).collect();
        assert_eq!(
            seen,
            [
                ("Alpha", Change::OnlyLeft),
                ("Mid", Change::OnlyRight),
                ("Zed", Change::OnlyLeft),
            ]
        );
        assert_eq!(found[0].lines, [DiffLine::Removed("b".to_owned())]);
        assert_eq!(found[1].lines, [DiffLine::Added("c".to_owned())]);
    }

    // The same name as a table on one side and a view on the other is two objects, not one.
    #[test]
    fn the_same_name_of_another_kind_is_not_paired() {
        let left = [object("dbo", "x", ObjectKind::Table, "[a] INT")];
        let right = [object("dbo", "x", ObjectKind::View, "[a] INT")];

        assert_eq!(compare(&left, &right, false).len(), 2);
    }

    // Quadratic pairing or matching would blow the 5 s budget on 5 000 changed objects.
    #[test]
    fn five_thousand_objects_compare_within_five_seconds() {
        let body = |tag: &str| {
            (0..40)
                .map(|n| format!("    SELECT {n} -- {tag}"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let left: Vec<_> = (0..5000)
            .map(|n| proc(&format!("p{n}"), &body("a")))
            .collect();
        let right: Vec<_> = (0..5000)
            .rev()
            .map(|n| proc(&format!("p{n}"), &body(if n % 2 == 0 { "a" } else { "b" })))
            .collect();

        let started = Instant::now();
        let found = compare(&left, &right, true);

        assert_eq!(found.len(), 2500);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    // A rewrite of two huge scripts must fall back instead of building a quadratic table.
    #[test]
    fn a_huge_rewrite_diffs_as_removed_then_added() {
        let text = |tag: &str| {
            (0..3000)
                .map(|n| format!("{tag}{n}"))
                .collect::<Vec<_>>()
                .join("\n")
        };

        let found = compare(&[proc("P", &text("a"))], &[proc("P", &text("b"))], false);

        assert_eq!(found[0].lines.len(), 6000);
        assert!(matches!(found[0].lines[2999], DiffLine::Removed(_)));
        assert!(matches!(found[0].lines[3000], DiffLine::Added(_)));
    }
}
