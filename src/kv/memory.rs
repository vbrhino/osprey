//! Memory analysis of a Redis keyspace: what a sample of keys weighs, scaled to the whole keyspace.

use std::collections::BTreeMap;

use crate::engine::health::bytes;
use crate::model::result::{ColumnMeta, ResultSet};

/// Keys an analysis samples unless the caller asks for another number.
pub const DEFAULT_SAMPLE: usize = 10_000;
/// Rows of the top-keys, namespaces and no-TTL tables.
const TOP: usize = 20;
/// The namespace of a key that has no `:` in its name.
const NO_NAMESPACE: &str = "(no namespace)";

/// What the server said about one sampled key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyUsage {
    /// The key.
    pub key: String,
    /// Its `TYPE` reply.
    pub kind: String,
    /// Its `MEMORY USAGE` reply, in bytes.
    pub bytes: u64,
    /// Seconds to live from its `TTL` reply; `None` for a key that never expires.
    pub ttl: Option<u64>,
}

/// The tables of one analysis: the summary with the sample size and the extrapolation note, memory
/// per type, the 20 largest keys, the 20 largest namespaces (the part of a key before its first
/// `:`) and the 20 largest keys without a TTL. `keyspace` is the number of keys the server holds.
pub fn report(usages: &[KeyUsage], keyspace: u64) -> Vec<ResultSet> {
    let scale = Scale::of(usages.len() as u64, keyspace);
    vec![
        summary(usages, scale),
        by_type(usages, scale),
        top_keys(usages.iter().collect()),
        namespaces(usages, scale),
        top_keys(usages.iter().filter(|usage| usage.ttl.is_none()).collect()),
    ]
}

/// How a figure of the sample grows to the keyspace.
#[derive(Clone, Copy)]
struct Scale {
    sampled: u64,
    keyspace: u64,
}

impl Scale {
    /// A sample that holds every key of the server is exact; one that holds more keys than the
    /// server counted (keys written while the scan ran) is too.
    fn of(sampled: u64, keyspace: u64) -> Self {
        Scale {
            sampled,
            keyspace: keyspace.max(sampled),
        }
    }

    fn exact(self) -> bool {
        self.sampled == self.keyspace
    }

    /// `figure` of the sample, scaled to the keyspace.
    fn up(self, figure: u64) -> u64 {
        if self.sampled == 0 {
            return 0;
        }
        let scaled = u128::from(figure) * u128::from(self.keyspace) / u128::from(self.sampled);
        u64::try_from(scaled).unwrap_or(u64::MAX)
    }
}

fn summary(usages: &[KeyUsage], scale: Scale) -> ResultSet {
    let mut set = table(&[("figure", ""), ("value", "")]);
    let sampled_bytes: u64 = usages.iter().map(|usage| usage.bytes).sum();
    let no_ttl = usages.iter().filter(|usage| usage.ttl.is_none()).count() as u64;
    let note = if scale.exact() {
        "the whole keyspace was sampled; totals are exact"
    } else {
        "sampled in SCAN order; totals are extrapolated to the keyspace"
    };
    row(&mut set, &["note", note]);
    row(
        &mut set,
        &[
            "sample",
            &format!("{} of {} keys", usages.len(), scale.keyspace),
        ],
    );
    row(
        &mut set,
        &["sampled memory", &format!("{} bytes", sampled_bytes)],
    );
    row(
        &mut set,
        &[
            "memory (extrapolated)",
            &format!(
                "{} bytes ({})",
                scale.up(sampled_bytes),
                bytes(scale.up(sampled_bytes))
            ),
        ],
    );
    row(
        &mut set,
        &[
            "keys without TTL",
            &format!("{no_ttl} sampled, {} extrapolated", scale.up(no_ttl)),
        ],
    );
    set
}

fn by_type(usages: &[KeyUsage], scale: Scale) -> ResultSet {
    let mut set = table(&[
        ("type", ""),
        ("sampled keys", "int"),
        ("sampled bytes", "int"),
        ("keys (extrapolated)", "int"),
        ("bytes (extrapolated)", "int"),
    ]);
    for (kind, (keys, total)) in group(usages, |usage| usage.kind.clone()) {
        row(
            &mut set,
            &[
                &kind,
                &keys.to_string(),
                &total.to_string(),
                &scale.up(keys).to_string(),
                &scale.up(total).to_string(),
            ],
        );
    }
    set
}

fn namespaces(usages: &[KeyUsage], scale: Scale) -> ResultSet {
    let mut set = table(&[
        ("namespace", ""),
        ("sampled keys", "int"),
        ("sampled bytes", "int"),
        ("keys (extrapolated)", "int"),
        ("bytes (extrapolated)", "int"),
    ]);
    let mut groups: Vec<_> = group(usages, |usage| namespace_of(&usage.key))
        .into_iter()
        .collect();
    groups.sort_by(|a, b| b.1.1.cmp(&a.1.1).then_with(|| a.0.cmp(&b.0)));
    for (name, (keys, total)) in groups.into_iter().take(TOP) {
        row(
            &mut set,
            &[
                &name,
                &keys.to_string(),
                &total.to_string(),
                &scale.up(keys).to_string(),
                &scale.up(total).to_string(),
            ],
        );
    }
    set
}

fn top_keys(mut keys: Vec<&KeyUsage>) -> ResultSet {
    let mut set = table(&[
        ("#", "int"),
        ("key", ""),
        ("type", ""),
        ("bytes", "int"),
        ("ttl (s)", "int"),
    ]);
    keys.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.key.cmp(&b.key)));
    for (rank, usage) in keys.into_iter().take(TOP).enumerate() {
        let ttl = usage
            .ttl
            .map_or_else(|| "none".to_owned(), |seconds| seconds.to_string());
        row(
            &mut set,
            &[
                &(rank + 1).to_string(),
                &usage.key,
                &usage.kind,
                &usage.bytes.to_string(),
                &ttl,
            ],
        );
    }
    set
}

/// Keys and bytes per group, groups in name order.
fn group(usages: &[KeyUsage], name: impl Fn(&KeyUsage) -> String) -> BTreeMap<String, (u64, u64)> {
    let mut groups: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for usage in usages {
        let entry = groups.entry(name(usage)).or_default();
        entry.0 += 1;
        entry.1 += usage.bytes;
    }
    groups
}

fn namespace_of(key: &str) -> String {
    match key.split_once(':') {
        Some((head, _)) => format!("{head}:"),
        None => NO_NAMESPACE.to_owned(),
    }
}

/// An empty table with these `(name, type_name)` columns.
fn table(spec: &[(&str, &str)]) -> ResultSet {
    let columns = spec
        .iter()
        .map(|(name, type_name)| ColumnMeta {
            name: (*name).to_owned(),
            type_name: (*type_name).to_owned(),
        })
        .collect();
    ResultSet::new(columns)
}

fn row(set: &mut ResultSet, cells: &[&str]) {
    for cell in cells {
        let _ = set.push_cell(|out| {
            out.push_str(cell);
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(key: &str, kind: &str, bytes: u64, ttl: Option<u64>) -> KeyUsage {
        KeyUsage {
            key: key.to_owned(),
            kind: kind.to_owned(),
            bytes,
            ttl,
        }
    }

    fn cell(set: &ResultSet, row: usize, col: usize) -> &str {
        set.cell(row, col).unwrap_or("<null>")
    }

    // A ranking that sorts ascending, or by name, would put a small key first and hide the one
    // that eats the memory.
    #[test]
    fn the_largest_key_ranks_first() {
        let usages = [
            usage("a", "string", 10, None),
            usage("big", "hash", 9_000, Some(5)),
            usage("b", "string", 400, None),
        ];
        let top = &report(&usages, 3)[2];
        assert_eq!(cell(top, 0, 1), "big");
        assert_eq!(cell(top, 1, 1), "b");
        assert_eq!(cell(top, 0, 4), "5");
    }

    // The user must be told it is a sample and that totals are scaled: 2 of 10 keys weighing 100
    // bytes means about 500, and the note says so.
    #[test]
    fn a_partial_sample_is_stated_and_extrapolated() {
        let usages = [
            usage("a", "string", 40, None),
            usage("b", "string", 60, None),
        ];
        let summary = &report(&usages, 10)[0];
        assert!(cell(summary, 0, 1).contains("extrapolated"));
        assert_eq!(cell(summary, 1, 1), "2 of 10 keys");
        assert!(cell(summary, 3, 1).starts_with("500 bytes"));
    }

    // Scaling an exact sample would still be right, but claiming "extrapolated" for it would be a
    // lie about how far to trust the numbers.
    #[test]
    fn a_whole_keyspace_sample_is_exact() {
        let usages = [usage("a", "string", 40, None)];
        let summary = &report(&usages, 1)[0];
        assert!(cell(summary, 0, 1).contains("exact"));
        assert!(cell(summary, 3, 1).starts_with("40 bytes"));
    }

    // Keys written while the scan ran can make the sample larger than DBSIZE said; scaling by a
    // factor below 1 would shrink the totals under what was measured.
    #[test]
    fn a_keyspace_smaller_than_the_sample_never_shrinks_totals() {
        let usages = [
            usage("a", "string", 40, None),
            usage("b", "string", 60, None),
        ];
        let summary = &report(&usages, 1)[0];
        assert!(cell(summary, 3, 1).starts_with("100 bytes"));
    }

    // Namespaces rank by bytes, not by key count, and a key without ':' must not vanish.
    #[test]
    fn namespaces_rank_by_bytes_and_keep_keys_without_a_prefix() {
        let usages = [
            usage("shop:1", "string", 10, None),
            usage("shop:2", "string", 10, None),
            usage("cache:1", "string", 500, None),
            usage("loose", "string", 5, None),
        ];
        let spaces = &report(&usages, 4)[3];
        assert_eq!(cell(spaces, 0, 0), "cache:");
        assert_eq!(cell(spaces, 1, 0), "shop:");
        assert_eq!(cell(spaces, 1, 1), "2");
        assert_eq!(cell(spaces, 2, 0), NO_NAMESPACE);
    }

    // Only keys that never expire belong in the no-TTL table.
    #[test]
    fn keys_with_a_ttl_stay_out_of_the_no_ttl_table() {
        let usages = [
            usage("temp", "string", 900, Some(30)),
            usage("forever", "string", 10, None),
        ];
        let table = &report(&usages, 2)[4];
        assert_eq!(table.row_count(), 1);
        assert_eq!(cell(table, 0, 1), "forever");
    }

    // The per-type table has to add bytes per type and scale both columns by the keyspace factor:
    // 3 sampled of 6 keys doubles every figure.
    #[test]
    fn memory_per_type_sums_bytes_and_scales_both_columns() {
        let usages = [
            usage("a", "string", 10, None),
            usage("b", "string", 30, None),
            usage("c", "hash", 100, None),
        ];
        let kinds = &report(&usages, 6)[1];
        assert_eq!(kinds.row_count(), 2);
        let hash: Vec<_> = (0..5).map(|col| cell(kinds, 0, col)).collect();
        assert_eq!(hash, ["hash", "1", "100", "2", "200"]);
        let string: Vec<_> = (0..5).map(|col| cell(kinds, 1, col)).collect();
        assert_eq!(string, ["string", "2", "40", "4", "80"]);
    }

    // Namespaces repeat the scaling of the types; a namespace table that showed sampled figures
    // under an "extrapolated" header would understate every namespace.
    #[test]
    fn namespaces_scale_their_extrapolated_columns() {
        let usages = [
            usage("shop:1", "string", 10, None),
            usage("shop:2", "string", 30, None),
        ];
        let spaces = &report(&usages, 8)[3];
        let row: Vec<_> = (0..5).map(|col| cell(spaces, 0, col)).collect();
        assert_eq!(row, ["shop:", "2", "40", "8", "160"]);
    }

    // Twenty-five keys must give twenty rows in each ranked table, or a big keyspace floods the grid.
    #[test]
    fn ranked_tables_stop_at_twenty_rows() {
        let usages: Vec<_> = (0..25)
            .map(|n| usage(&format!("ns{n}:key"), "string", n, None))
            .collect();
        let sets = report(&usages, 25);
        for index in [2, 3, 4] {
            assert_eq!(sets[index].row_count(), TOP, "table {index}");
        }
    }

    // An empty database has nothing to scale: the division by the sample size must not panic and the
    // summary must call the empty sample exact.
    #[test]
    fn an_empty_sample_reports_zero_and_exact() {
        let summary = &report(&[], 0)[0];
        assert!(cell(summary, 0, 1).contains("exact"));
        assert_eq!(cell(summary, 1, 1), "0 of 0 keys");
        assert!(cell(summary, 3, 1).starts_with("0 bytes"));
    }

    // The summary has to give the sampled memory and the keys without a TTL, sampled and scaled.
    #[test]
    fn the_summary_counts_sampled_memory_and_keys_without_a_ttl() {
        let usages = [
            usage("a", "string", 40, None),
            usage("b", "string", 60, Some(9)),
        ];
        let summary = &report(&usages, 4)[0];
        assert_eq!(cell(summary, 2, 1), "100 bytes");
        assert_eq!(cell(summary, 4, 1), "1 sampled, 2 extrapolated");
    }
}
