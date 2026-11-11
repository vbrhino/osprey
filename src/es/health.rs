//! The Elasticsearch health: the levels the answers of the cluster APIs are judged by.

use serde_json::Value;

use crate::engine::health::{Health, HealthItem, Level};

/// Disk use above this percentage of a node needs attention soon.
const DISK_WARN_USED: f64 = 85.0;
/// Disk use above this percentage of a node needs attention now.
const DISK_BAD_USED: f64 = 90.0;
/// Heap use above this percentage of a node needs attention soon.
const HEAP_WARN_USED: f64 = 75.0;
/// Heap use above this percentage of a node needs attention now.
const HEAP_BAD_USED: f64 = 90.0;

/// Judges the answers of `_cluster/health`, `_cat/allocation?format=json&bytes=b` and
/// `_nodes/stats/jvm`: the items in display order and the headline, which is the most severe item at
/// warn or worse, else the cluster status. An answer that is missing (a call that failed passes
/// `Value::Null`) makes its figures `n/a` items.
pub fn assess(health: &Value, allocation: &Value, nodes_stats: &Value) -> Health {
    let items = vec![
        status_item(health),
        nodes_item(health),
        unassigned_item(health),
        disk_item(allocation),
        heap_item(nodes_stats),
    ];
    let headline = headline(&items);
    Health { items, headline }
}

fn item(label: &str, value: String, level: Level) -> HealthItem {
    HealthItem {
        label: label.to_owned(),
        value,
        level,
    }
}

fn unavailable(label: &str) -> HealthItem {
    item(label, "n/a".to_owned(), Level::Unknown)
}

/// A JSON number, or a number written as text, as the `_cat` APIs send them.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

/// `warn` and `bad` are exclusive upper bounds of the fine range.
fn level_above(percent: f64, warn: f64, bad: f64) -> Level {
    if percent > bad {
        Level::Bad
    } else if percent > warn {
        Level::Warn
    } else {
        Level::Ok
    }
}

fn status_item(health: &Value) -> HealthItem {
    let (status, level) = match health["status"].as_str() {
        Some(status @ "green") => (status, Level::Ok),
        Some(status @ "yellow") => (status, Level::Warn),
        Some(status @ "red") => (status, Level::Bad),
        _ => return unavailable("Status"),
    };
    item("Status", status.to_owned(), level)
}

fn nodes_item(health: &Value) -> HealthItem {
    match number(&health["number_of_nodes"]) {
        Some(n) => item("Nodes", format!("{n:.0}"), Level::Ok),
        None => unavailable("Nodes"),
    }
}

fn unassigned_item(health: &Value) -> HealthItem {
    match number(&health["unassigned_shards"]) {
        Some(n) => item("Unassigned shards", format!("{n:.0}"), Level::Ok),
        None => unavailable("Unassigned shards"),
    }
}

/// The fullest disk of any node; the `UNASSIGNED` row of `_cat/allocation` has no percentage.
fn disk_item(allocation: &Value) -> HealthItem {
    let fullest = allocation
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| number(&row["disk.percent"]))
        .max_by(f64::total_cmp);
    match fullest {
        Some(percent) => item(
            "Disk",
            format!("{percent:.0} % used"),
            level_above(percent, DISK_WARN_USED, DISK_BAD_USED),
        ),
        None => unavailable("Disk"),
    }
}

/// The fullest JVM heap of any node.
fn heap_item(nodes_stats: &Value) -> HealthItem {
    let fullest = nodes_stats["nodes"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, node)| number(&node["jvm"]["mem"]["heap_used_percent"]))
        .max_by(f64::total_cmp);
    match fullest {
        Some(percent) => item(
            "Heap",
            format!("{percent:.0} % used"),
            level_above(percent, HEAP_WARN_USED, HEAP_BAD_USED),
        ),
        None => unavailable("Heap"),
    }
}

fn headline(items: &[HealthItem]) -> String {
    let worst = items
        .iter()
        .filter(|item| item.level >= Level::Warn)
        .max_by_key(|item| item.level);
    let shown = worst.or_else(|| items.first());
    shown.map_or_else(String::new, |item| {
        format!("{} {}", item.label.to_lowercase(), item.value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The level of the item labelled `label`.
    fn level(health: &Health, label: &str) -> Level {
        health
            .items
            .iter()
            .find(|item| item.label == label)
            .unwrap()
            .level
    }

    fn cluster(status: &str) -> Value {
        json!({"status": status, "number_of_nodes": 3, "unassigned_shards": 0})
    }

    fn disk(percent: &str) -> Value {
        json!([{"node": "a", "disk.percent": "10"}, {"node": "b", "disk.percent": percent},
               {"node": "UNASSIGNED", "disk.percent": null}])
    }

    fn heap(percent: u32) -> Value {
        json!({"nodes": {"x": {"jvm": {"mem": {"heap_used_percent": 12}}},
                         "y": {"jvm": {"mem": {"heap_used_percent": percent}}}}})
    }

    // The status colours map to the levels; a swapped pair hides a red cluster or cries wolf on green.
    #[test]
    fn status_yellow_warns_and_red_is_bad() {
        let levels: Vec<Level> = ["green", "yellow", "red"]
            .iter()
            .map(|s| level(&assess(&cluster(s), &disk("10"), &heap(10)), "Status"))
            .collect();
        assert_eq!(levels, [Level::Ok, Level::Warn, Level::Bad]);
    }

    // The thresholds are exclusive and judged on the fullest node, not the first or the average.
    #[test]
    fn disk_levels_follow_the_fullest_node() {
        let at = |p: &str| level(&assess(&cluster("green"), &disk(p), &heap(10)), "Disk");
        assert_eq!(at("85"), Level::Ok);
        assert_eq!(at("87"), Level::Warn);
        assert_eq!(at("90"), Level::Warn);
        assert_eq!(at("92"), Level::Bad);
    }

    // Heap has its own, lower thresholds than disk.
    #[test]
    fn heap_levels_follow_the_fullest_node() {
        let at = |p: u32| level(&assess(&cluster("green"), &disk("10"), &heap(p)), "Heap");
        assert_eq!(at(75), Level::Ok);
        assert_eq!(at(80), Level::Warn);
        assert_eq!(at(91), Level::Bad);
    }

    // One failed call must blank only its own figures, and the headline must name the worst item.
    #[test]
    fn a_missing_answer_is_na_and_the_headline_names_the_worst() {
        let health = assess(&cluster("yellow"), &Value::Null, &Value::Null);
        assert_eq!(level(&health, "Status"), Level::Warn);
        assert_eq!(level(&health, "Disk"), Level::Unknown);
        assert_eq!(level(&health, "Heap"), Level::Unknown);
        assert_eq!(health.headline, "status yellow");
        let none = assess(&Value::Null, &Value::Null, &Value::Null);
        assert_eq!(level(&none, "Status"), Level::Unknown);
        assert_eq!(none.worst(), Level::Unknown);
    }
}
