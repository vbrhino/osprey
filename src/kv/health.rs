//! The Redis health: one `INFO` read and the levels its figures are judged by.

use std::collections::HashMap;

use redis::RedisError;

use crate::engine::health::{Health, HealthItem, Level, bytes};

/// Memory use above this percentage of `maxmemory` needs attention soon.
const MEMORY_WARN_USED: f64 = 80.0;
/// Memory use above this percentage of `maxmemory` needs attention now.
const MEMORY_BAD_USED: f64 = 95.0;

/// Reads `INFO` on the open connection and judges it; the error is the server's refusal or the
/// client's failure.
pub fn read(con: &mut redis::Connection) -> Result<Health, RedisError> {
    let info: String = redis::cmd("INFO").query(con)?;
    Ok(assess(&info))
}

/// Judges the text of an `INFO` reply: the items in display order and the headline, which is the
/// most severe item at warn or worse, else the memory in use. A figure the reply lacks is an
/// `n/a` item.
pub fn assess(info: &str) -> Health {
    let fields = parse(info);
    let items = vec![
        memory_item(&fields),
        fragmentation_item(&fields),
        clients_item(&fields),
        blocked_item(&fields),
        uptime_item(&fields),
        persistence_item(&fields),
        keys_item(&fields),
        evicted_item(&fields),
        role_item(&fields),
    ];
    let headline = headline(&items);
    Health { items, headline }
}

/// The `key:value` lines of an `INFO` reply; section headers and blank lines carry none.
fn parse(info: &str) -> HashMap<&str, &str> {
    info.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(':'))
        .collect()
}

fn number(fields: &HashMap<&str, &str>, key: &str) -> Option<u64> {
    fields.get(key)?.parse().ok()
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

fn memory_item(fields: &HashMap<&str, &str>) -> HealthItem {
    let Some(used) = number(fields, "used_memory") else {
        return unavailable("Memory");
    };
    match number(fields, "maxmemory") {
        Some(max) if max > 0 => {
            let percent = used as f64 * 100.0 / max as f64;
            let level = if percent > MEMORY_BAD_USED {
                Level::Bad
            } else if percent > MEMORY_WARN_USED {
                Level::Warn
            } else {
                Level::Ok
            };
            item(
                "Memory",
                format!("{} of {} ({percent:.0} %)", bytes(used), bytes(max)),
                level,
            )
        }
        _ => item("Memory", format!("{} · no limit", bytes(used)), Level::Ok),
    }
}

fn fragmentation_item(fields: &HashMap<&str, &str>) -> HealthItem {
    match fields.get("mem_fragmentation_ratio") {
        Some(ratio) => item("Fragmentation", (*ratio).to_owned(), Level::Ok),
        None => unavailable("Fragmentation"),
    }
}

fn clients_item(fields: &HashMap<&str, &str>) -> HealthItem {
    match number(fields, "connected_clients") {
        Some(n) => item("Clients", n.to_string(), Level::Ok),
        None => unavailable("Clients"),
    }
}

fn blocked_item(fields: &HashMap<&str, &str>) -> HealthItem {
    match number(fields, "blocked_clients") {
        Some(0) => item("Blocked clients", "0".to_owned(), Level::Ok),
        Some(n) => item("Blocked clients", n.to_string(), Level::Warn),
        None => unavailable("Blocked clients"),
    }
}

fn uptime_item(fields: &HashMap<&str, &str>) -> HealthItem {
    match number(fields, "uptime_in_seconds") {
        Some(seconds) => item("Uptime", uptime(seconds), Level::Ok),
        None => unavailable("Uptime"),
    }
}

fn uptime(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

/// The last RDB save, and the last AOF write when the append-only file is on.
fn persistence_item(fields: &HashMap<&str, &str>) -> HealthItem {
    let Some(rdb) = fields.get("rdb_last_bgsave_status") else {
        return unavailable("Persistence");
    };
    let mut level = status_level(rdb);
    let mut value = format!("RDB {rdb}");
    if fields.get("aof_enabled") == Some(&"1") {
        let aof = fields.get("aof_last_write_status").copied().unwrap_or("?");
        level = level.max(status_level(aof));
        value.push_str(&format!(" · AOF {aof}"));
    } else {
        value.push_str(" · AOF off");
    }
    item("Persistence", value, level)
}

fn status_level(status: &str) -> Level {
    match status {
        "ok" => Level::Ok,
        "err" => Level::Bad,
        _ => Level::Unknown,
    }
}

/// The keys per database, from the `db0:keys=5,expires=0,avg_ttl=0` lines.
fn keys_item(fields: &HashMap<&str, &str>) -> HealthItem {
    let mut dbs: Vec<(u32, u64)> = fields
        .iter()
        .filter_map(|(name, stats)| {
            let index = name.strip_prefix("db")?.parse().ok()?;
            let keys = stats
                .split(',')
                .find_map(|part| part.strip_prefix("keys="))?
                .parse()
                .ok()?;
            Some((index, keys))
        })
        .collect();
    dbs.sort_unstable();
    let value = if dbs.is_empty() {
        "none".to_owned()
    } else {
        dbs.iter()
            .map(|(index, keys)| format!("db{index}: {keys}"))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    item("Keys", value, Level::Ok)
}

fn evicted_item(fields: &HashMap<&str, &str>) -> HealthItem {
    match number(fields, "evicted_keys") {
        Some(n) => item("Evicted keys", n.to_string(), Level::Ok),
        None => unavailable("Evicted keys"),
    }
}

fn role_item(fields: &HashMap<&str, &str>) -> HealthItem {
    match fields.get("role") {
        Some(role) => item("Role", (*role).to_owned(), Level::Ok),
        None => unavailable("Role"),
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

    /// An `INFO` reply of a healthy server with the given lines replaced or added.
    fn info_with(overrides: &[(&str, &str)]) -> String {
        let mut lines: Vec<(String, String)> = [
            ("used_memory", "1048576"),
            ("maxmemory", "0"),
            ("mem_fragmentation_ratio", "1.10"),
            ("connected_clients", "3"),
            ("blocked_clients", "0"),
            ("uptime_in_seconds", "7500"),
            ("rdb_last_bgsave_status", "ok"),
            ("aof_enabled", "0"),
            ("evicted_keys", "0"),
            ("role", "master"),
            ("db0", "keys=5,expires=0,avg_ttl=0"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .to_vec();
        for (key, value) in overrides {
            lines.retain(|(k, _)| k != key);
            lines.push(((*key).to_owned(), (*value).to_owned()));
        }
        let mut text = String::from("# Server\r\nredis_version:7.2.4\r\n\r\n# Memory\r\n");
        for (key, value) in lines {
            text.push_str(&format!("{key}:{value}\r\n"));
        }
        text
    }

    fn level_of(health: &Health, label: &str) -> Level {
        health
            .items
            .iter()
            .find(|item| item.label == label)
            .map(|item| item.level)
            .unwrap_or_else(|| panic!("no item {label}"))
    }

    fn value_of<'a>(health: &'a Health, label: &str) -> &'a str {
        health
            .items
            .iter()
            .find(|item| item.label == label)
            .map(|item| item.value.as_str())
            .unwrap_or_else(|| panic!("no item {label}"))
    }

    // maxmemory 0 means no limit: dividing by it would report an infinite, bad use.
    #[test]
    fn maxmemory_zero_is_no_limit_and_never_bad() {
        let health = assess(&info_with(&[("used_memory", "999999999")]));
        assert_eq!(level_of(&health, "Memory"), Level::Ok);
        assert!(value_of(&health, "Memory").ends_with("no limit"));
    }

    // The levels are strictly above 80 % and 95 %: the boundary itself is still fine.
    #[test]
    fn memory_levels_step_at_80_and_95_percent_of_maxmemory() {
        let level = |used: &str| {
            let health = assess(&info_with(&[("maxmemory", "1000"), ("used_memory", used)]));
            level_of(&health, "Memory")
        };
        assert_eq!(level("800"), Level::Ok);
        assert_eq!(level("801"), Level::Warn);
        assert_eq!(level("950"), Level::Warn);
        assert_eq!(level("951"), Level::Bad);
    }

    // A failed save is the one thing the user must not miss: err on either store is bad, and the
    // AOF status is ignored while the append-only file is off.
    #[test]
    fn a_failed_rdb_save_or_aof_write_is_bad_but_aof_counts_only_when_on() {
        let rdb = assess(&info_with(&[("rdb_last_bgsave_status", "err")]));
        assert_eq!(level_of(&rdb, "Persistence"), Level::Bad);

        let aof = assess(&info_with(&[
            ("aof_enabled", "1"),
            ("aof_last_write_status", "err"),
        ]));
        assert_eq!(level_of(&aof, "Persistence"), Level::Bad);
        assert_eq!(value_of(&aof, "Persistence"), "RDB ok · AOF err");

        let off = assess(&info_with(&[("aof_last_write_status", "err")]));
        assert_eq!(level_of(&off, "Persistence"), Level::Ok);
    }

    // Blocked clients warn from the first one, and the warning reaches the headline.
    #[test]
    fn blocked_clients_warn_and_lead_the_headline() {
        let health = assess(&info_with(&[("blocked_clients", "2")]));
        assert_eq!(level_of(&health, "Blocked clients"), Level::Warn);
        assert_eq!(health.worst(), Level::Warn);
        assert_eq!(health.headline, "blocked clients 2");
    }

    // Keys come from `dbN:keys=..` lines in index order, not from the order the map yields them.
    #[test]
    fn keys_are_listed_per_database_in_index_order() {
        let mut info = info_with(&[]);
        info.push_str("db10:keys=7,expires=1,avg_ttl=5\r\ndb2:keys=3,expires=0,avg_ttl=0\r\n");
        let health = assess(&info);
        assert_eq!(value_of(&health, "Keys"), "db0: 5 · db2: 3 · db10: 7");

        let empty = assess(&info_with(&[("db0", "")]));
        assert_eq!(value_of(&empty, "Keys"), "none");
    }

    // A server that hides a field (ACL, old version) must not fail the rest of the read.
    #[test]
    fn a_missing_figure_is_an_unknown_item_and_the_rest_stay() {
        let info = "# Clients\r\nconnected_clients:4\r\n";
        let health = assess(info);
        assert_eq!(level_of(&health, "Memory"), Level::Unknown);
        assert_eq!(level_of(&health, "Persistence"), Level::Unknown);
        assert_eq!(value_of(&health, "Clients"), "4");
    }

    // The healthy headline is the memory in use, and uptime steps from minutes to hours to days.
    #[test]
    fn the_healthy_headline_is_the_memory_and_uptime_steps_by_unit() {
        let health = assess(&info_with(&[]));
        assert_eq!(health.headline, "memory 1,0 MB · no limit");
        assert_eq!(value_of(&health, "Uptime"), "2h 5m");
        let uptime = |seconds: &str| {
            let health = assess(&info_with(&[("uptime_in_seconds", seconds)]));
            value_of(&health, "Uptime").to_owned()
        };
        assert_eq!(uptime("3540"), "59m");
        assert_eq!(uptime("183600"), "2d 3h");
    }
}
