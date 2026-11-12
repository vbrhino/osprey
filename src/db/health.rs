//! The SQL Server health queries and the levels they are judged by.

use tiberius::error::Error;
use tiberius::{Client, Row};
use tokio::net::TcpStream;
use tokio_util::compat::Compat;

use crate::engine::health::{Health, HealthItem, Level, bytes};

/// The server's start time, as seconds up.
const UPTIME_QUERY: &str = "SELECT CAST(DATEDIFF(SECOND, sqlserver_start_time, SYSDATETIME()) AS bigint) \
    FROM sys.dm_os_sys_info";
/// Free and total bytes of every volume that holds a file of the current database.
const VOLUME_QUERY: &str = "SELECT DISTINCT CAST(vs.volume_mount_point AS nvarchar(512)), \
    CAST(vs.total_bytes AS bigint), CAST(vs.available_bytes AS bigint) \
    FROM sys.master_files mf \
    CROSS APPLY sys.dm_os_volume_stats(mf.database_id, mf.file_id) vs \
    WHERE mf.database_id = DB_ID()";
/// Bytes in the data files of the current database.
const DATA_SIZE_QUERY: &str = "SELECT CAST(SUM(CAST(size AS bigint)) * 8192 AS bigint) \
    FROM sys.database_files WHERE type = 0";
/// Size and used percentage of the log of the current database.
const LOG_QUERY: &str = "SELECT CAST(total_log_size_in_bytes AS bigint), \
    CAST(used_log_space_in_percent AS float) FROM sys.dm_db_log_space_usage";
/// Recovery model of the current database and what keeps its log from being reused.
const RECOVERY_QUERY: &str = "SELECT CAST(recovery_model_desc AS nvarchar(60)), \
    CAST(log_reuse_wait_desc AS nvarchar(60)) FROM sys.databases WHERE database_id = DB_ID()";
/// Hours since the last full and the last log backup of the current database; NULL for never.
const BACKUP_QUERY: &str = "SELECT \
    CAST(DATEDIFF(HOUR, MAX(CASE WHEN type = 'D' THEN backup_finish_date END), GETDATE()) AS bigint), \
    CAST(DATEDIFF(HOUR, MAX(CASE WHEN type = 'L' THEN backup_finish_date END), GETDATE()) AS bigint) \
    FROM msdb.dbo.backupset WHERE database_name = DB_NAME()";
/// Requests that wait for another session.
const BLOCKED_QUERY: &str = "SELECT COUNT_BIG(*) FROM sys.dm_exec_requests \
    WHERE blocking_session_id <> 0";
/// Bytes the server process holds in physical memory.
const MEMORY_QUERY: &str = "SELECT CAST(physical_memory_in_use_kb AS bigint) * 1024 \
    FROM sys.dm_os_process_memory";

/// The error numbers that mean the login lacks a permission: 229 and 230 (object), 262 and 297 and
/// 300 (server and database state), 916 (the database cannot be opened).
const DENIED: [u32; 6] = [229, 230, 262, 297, 300, 916];
/// A volume with less free space than this percentage needs attention soon.
const DISK_WARN_FREE: f64 = 20.0;
/// A volume with less free space than this percentage needs attention now.
const DISK_BAD_FREE: f64 = 10.0;
/// A log fuller than this percentage needs attention soon.
const LOG_WARN_USED: f64 = 80.0;
/// A log fuller than this percentage needs attention now.
const LOG_BAD_USED: f64 = 95.0;
/// Hours a database may go without a full backup: 7 days.
const FULL_BACKUP_MAX_HOURS: u64 = 7 * 24;
/// Hours a `FULL` database may go without a log backup.
const LOG_BACKUP_MAX_HOURS: u64 = 24;

/// One figure as the server answered it: the value, or what the login needs to read it.
type Figure<T> = Result<T, String>;

struct Volume {
    mount: String,
    total: u64,
    free: u64,
}

struct LogUsage {
    total: u64,
    used_percent: f64,
}

struct Recovery {
    model: String,
    reuse_wait: String,
}

struct Backups {
    full_hours_ago: Option<u64>,
    log_hours_ago: Option<u64>,
}

/// What the health queries answered, before any level is applied.
pub struct SqlHealthRaw {
    uptime_seconds: Figure<u64>,
    volumes: Figure<Vec<Volume>>,
    data_bytes: Figure<u64>,
    log: Figure<LogUsage>,
    recovery: Figure<Recovery>,
    backups: Figure<Backups>,
    blocked: Figure<u64>,
    memory_bytes: Figure<u64>,
}

/// Runs the fixed health queries one by one on the open connection and judges the answers; a figure
/// the login may not read becomes an `n/a (needs …)` item, any other failure fails the whole read.
pub async fn read(client: &mut Client<Compat<TcpStream>>) -> Result<Health, String> {
    let raw = SqlHealthRaw {
        uptime_seconds: figure(client, UPTIME_QUERY, |rows| count(rows, 0)).await?,
        volumes: figure(client, VOLUME_QUERY, volumes).await?,
        data_bytes: figure(client, DATA_SIZE_QUERY, |rows| count(rows, 0)).await?,
        log: figure(client, LOG_QUERY, log_usage).await?,
        recovery: figure(client, RECOVERY_QUERY, recovery).await?,
        backups: figure(client, BACKUP_QUERY, backups).await?,
        blocked: figure(client, BLOCKED_QUERY, |rows| count(rows, 0)).await?,
        memory_bytes: figure(client, MEMORY_QUERY, |rows| count(rows, 0)).await?,
    };
    Ok(assess(&raw))
}

/// Applies the levels to the raw answers: the items in display order and the headline, which is the
/// most severe item at warn or worse, else the least free space of any volume.
pub fn assess(raw: &SqlHealthRaw) -> Health {
    let mut items = vec![match &raw.uptime_seconds {
        Ok(seconds) => item("Uptime", uptime(*seconds), Level::Ok),
        Err(reason) => unavailable("Uptime", reason),
    }];
    match &raw.volumes {
        Ok(volumes) => items.extend(volumes.iter().map(disk_item)),
        Err(reason) => items.push(unavailable("Disk", reason)),
    }
    items.push(match &raw.data_bytes {
        Ok(size) => item("Data size", bytes(*size), Level::Ok),
        Err(reason) => unavailable("Data size", reason),
    });
    items.push(match &raw.log {
        Ok(log) => log_item(log),
        Err(reason) => unavailable("Log", reason),
    });
    items.push(match &raw.recovery {
        Ok(recovery) => item(
            "Recovery model",
            format!(
                "{} · log reuse waits for {}",
                recovery.model, recovery.reuse_wait
            ),
            Level::Ok,
        ),
        Err(reason) => unavailable("Recovery model", reason),
    });
    match &raw.backups {
        Ok(backups) => {
            let full = backups
                .full_hours_ago
                .map_or_else(|| "never".to_owned(), ago);
            let full_level = if backups
                .full_hours_ago
                .is_none_or(|hours| hours > FULL_BACKUP_MAX_HOURS)
            {
                Level::Warn
            } else {
                Level::Ok
            };
            items.push(item("Last full backup", full, full_level));
            let model = raw.recovery.as_ref().ok().map(|r| r.model.as_str());
            items.push(log_backup_item(backups.log_hours_ago, model));
        }
        Err(reason) => items.push(unavailable("Backups", reason)),
    }
    items.push(match &raw.blocked {
        Ok(0) => item("Blocked requests", "0".to_owned(), Level::Ok),
        Ok(n) => item("Blocked requests", n.to_string(), Level::Warn),
        Err(reason) => unavailable("Blocked requests", reason),
    });
    items.push(match &raw.memory_bytes {
        Ok(size) => item("Memory in use", bytes(*size), Level::Ok),
        Err(reason) => unavailable("Memory in use", reason),
    });

    let headline = headline(&items, &raw.volumes);
    Health { items, headline }
}

fn item(label: &str, value: String, level: Level) -> HealthItem {
    HealthItem {
        label: label.to_owned(),
        value,
        level,
    }
}

fn unavailable(label: &str, reason: &str) -> HealthItem {
    item(label, format!("n/a ({reason})"), Level::Unknown)
}

fn disk_item(volume: &Volume) -> HealthItem {
    let free = free_percent(volume);
    let level = if free < DISK_BAD_FREE {
        Level::Bad
    } else if free < DISK_WARN_FREE {
        Level::Warn
    } else {
        Level::Ok
    };
    item(
        &format!("Disk {}", volume.mount),
        format!("{free:.0} % free of {}", bytes(volume.total)),
        level,
    )
}

fn free_percent(volume: &Volume) -> f64 {
    if volume.total == 0 {
        return 100.0;
    }
    volume.free as f64 * 100.0 / volume.total as f64
}

fn log_item(log: &LogUsage) -> HealthItem {
    let level = if log.used_percent > LOG_BAD_USED {
        Level::Bad
    } else if log.used_percent > LOG_WARN_USED {
        Level::Warn
    } else {
        Level::Ok
    };
    item(
        "Log",
        format!("{:.0} % used of {}", log.used_percent, bytes(log.total)),
        level,
    )
}

fn log_backup_item(hours_ago: Option<u64>, model: Option<&str>) -> HealthItem {
    let label = "Last log backup";
    if let Some(model) = model.filter(|model| *model != "FULL") {
        return item(label, format!("not needed ({model})"), Level::Ok);
    }
    let value = hours_ago.map_or_else(|| "never".to_owned(), ago);
    let stale = hours_ago.is_none_or(|hours| hours > LOG_BACKUP_MAX_HOURS);
    let level = if model.is_some() && stale {
        Level::Warn
    } else {
        Level::Ok
    };
    item(label, value, level)
}

fn headline(items: &[HealthItem], volumes: &Figure<Vec<Volume>>) -> String {
    let mut worst: Option<&HealthItem> = None;
    for candidate in items.iter().filter(|item| item.level >= Level::Warn) {
        if worst.is_none_or(|current| candidate.level > current.level) {
            worst = Some(candidate);
        }
    }
    if let Some(worst) = worst {
        return format!("{} {}", worst.label.to_lowercase(), worst.value);
    }
    let least = volumes
        .as_ref()
        .ok()
        .and_then(|volumes| volumes.iter().map(free_percent).reduce(f64::min));
    match least {
        Some(free) => format!("disk {free:.0} % free"),
        None => "disk n/a".to_owned(),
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

fn ago(hours: u64) -> String {
    if hours >= 48 {
        format!("{} d ago", hours / 24)
    } else {
        format!("{hours} h ago")
    }
}

/// Runs `sql` and reads its rows with `parse`; a refusal for permissions is a figure that says what
/// to ask for, any other failure ends the whole read.
async fn figure<T>(
    client: &mut Client<Compat<TcpStream>>,
    sql: &str,
    parse: impl FnOnce(&[Row]) -> Result<T, String>,
) -> Result<Figure<T>, String> {
    let answer = match client.simple_query(sql).await {
        Ok(stream) => stream.into_first_result().await,
        Err(error) => Err(error),
    };
    match answer {
        Ok(rows) => parse(&rows).map(Ok),
        Err(Error::Server(error)) if DENIED.contains(&error.code()) => {
            Ok(Err(needs(error.message())))
        }
        Err(error) => Err(error.to_string()),
    }
}

/// What the login needs, read from the server's refusal such as "VIEW SERVER STATE permission was
/// denied on object …" or "The SELECT permission was denied on the object …".
fn needs(message: &str) -> String {
    match message.split_once(" permission") {
        Some((permission, _)) => {
            format!("needs {}", permission.trim_start_matches("The "))
        }
        None => "needs access to the database".to_owned(),
    }
}

fn first(rows: &[Row]) -> Result<&Row, String> {
    rows.first()
        .ok_or_else(|| "the health query returned no row".to_owned())
}

fn count(rows: &[Row], column: usize) -> Result<u64, String> {
    let value = whole(first(rows)?, column)?;
    Ok(value.unwrap_or(0))
}

fn whole(row: &Row, column: usize) -> Result<Option<u64>, String> {
    let value = row
        .try_get::<i64, _>(column)
        .map_err(|error| error.to_string())?;
    Ok(value.map(|value| u64::try_from(value).unwrap_or(0)))
}

fn text(row: &Row, column: usize) -> Result<String, String> {
    let value = row
        .try_get::<&str, _>(column)
        .map_err(|error| error.to_string())?;
    Ok(value.unwrap_or_default().to_owned())
}

fn volumes(rows: &[Row]) -> Result<Vec<Volume>, String> {
    let mut volumes = rows
        .iter()
        .map(|row| {
            Ok(Volume {
                mount: text(row, 0)?,
                total: whole(row, 1)?.unwrap_or(0),
                free: whole(row, 2)?.unwrap_or(0),
            })
        })
        .collect::<Result<Vec<Volume>, String>>()?;
    volumes.sort_by(|a, b| a.mount.cmp(&b.mount));
    Ok(volumes)
}

fn log_usage(rows: &[Row]) -> Result<LogUsage, String> {
    let row = first(rows)?;
    let used = row
        .try_get::<f64, _>(1)
        .map_err(|error| error.to_string())?;
    Ok(LogUsage {
        total: whole(row, 0)?.unwrap_or(0),
        used_percent: used.unwrap_or(0.0),
    })
}

fn recovery(rows: &[Row]) -> Result<Recovery, String> {
    let row = first(rows)?;
    Ok(Recovery {
        model: text(row, 0)?,
        reuse_wait: text(row, 1)?,
    })
}

fn backups(rows: &[Row]) -> Result<Backups, String> {
    let row = first(rows)?;
    Ok(Backups {
        full_hours_ago: whole(row, 0)?,
        log_hours_ago: whole(row, 1)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1024 * 1024 * 1024;

    fn healthy() -> SqlHealthRaw {
        SqlHealthRaw {
            uptime_seconds: Ok(90_000),
            volumes: Ok(vec![Volume {
                mount: "/data".to_owned(),
                total: 100 * GB,
                free: 72 * GB,
            }]),
            data_bytes: Ok(10 * GB),
            log: Ok(LogUsage {
                total: GB,
                used_percent: 40.0,
            }),
            recovery: Ok(Recovery {
                model: "FULL".to_owned(),
                reuse_wait: "NOTHING".to_owned(),
            }),
            backups: Ok(Backups {
                full_hours_ago: Some(5),
                log_hours_ago: Some(1),
            }),
            blocked: Ok(0),
            memory_bytes: Ok(2 * GB),
        }
    }

    fn level_of(health: &Health, label: &str) -> Level {
        health
            .items
            .iter()
            .find(|item| item.label.starts_with(label))
            .map(|item| item.level)
            .unwrap_or_else(|| panic!("no item {label}"))
    }

    // A threshold off by a comparison (<= for <) or applied to used instead of free space would
    // let a nearly full volume read as healthy.
    #[test]
    fn a_volume_is_warn_below_20_percent_free_and_bad_below_10() {
        for (free, level) in [
            (72, Level::Ok),
            (20, Level::Ok),
            (15, Level::Warn),
            (10, Level::Warn),
            (8, Level::Bad),
        ] {
            let mut raw = healthy();
            raw.volumes = Ok(vec![Volume {
                mount: "/data".to_owned(),
                total: 100 * GB,
                free: free * GB,
            }]);
            assert_eq!(level_of(&assess(&raw), "Disk"), level, "{free} % free");
        }
    }

    // The log levels are on used space; reading them as free space would flag an empty log.
    #[test]
    fn a_log_is_warn_above_80_percent_used_and_bad_above_95() {
        for (used, level) in [
            (40.0, Level::Ok),
            (80.0, Level::Ok),
            (85.0, Level::Warn),
            (95.0, Level::Warn),
            (96.0, Level::Bad),
        ] {
            let mut raw = healthy();
            raw.log = Ok(LogUsage {
                total: GB,
                used_percent: used,
            });
            assert_eq!(level_of(&assess(&raw), "Log"), level, "{used} % used");
        }
    }

    // Only a FULL database needs log backups: SIMPLE must not warn about a missing one, and FULL
    // must warn about one that is stale or never made.
    #[test]
    fn a_full_database_without_a_log_backup_in_24_hours_is_warn() {
        for (model, hours, level) in [
            ("FULL", Some(30), Level::Warn),
            ("FULL", Some(24), Level::Ok),
            ("FULL", None, Level::Warn),
            ("SIMPLE", None, Level::Ok),
        ] {
            let mut raw = healthy();
            raw.recovery = Ok(Recovery {
                model: model.to_owned(),
                reuse_wait: "NOTHING".to_owned(),
            });
            raw.backups = Ok(Backups {
                full_hours_ago: Some(1),
                log_hours_ago: hours,
            });
            assert_eq!(
                level_of(&assess(&raw), "Last log backup"),
                level,
                "{model}, {hours:?}"
            );
        }
    }

    // Blocked requests above zero warn; a count that only shows never warns the user.
    #[test]
    fn blocked_requests_warn_from_the_first_one() {
        let mut raw = healthy();
        assert_eq!(level_of(&assess(&raw), "Blocked"), Level::Ok);
        raw.blocked = Ok(2);
        assert_eq!(level_of(&assess(&raw), "Blocked"), Level::Warn);
    }

    fn volume(mount: &str, free_gb: u64) -> Volume {
        Volume {
            mount: mount.to_owned(),
            total: 100 * GB,
            free: free_gb * GB,
        }
    }

    // The pill shows the most severe item, not the first one at warn or worse: the warn disk comes
    // before the bad log in display order and must lose to it.
    #[test]
    fn the_headline_is_the_most_severe_item() {
        let mut raw = healthy();
        raw.volumes = Ok(vec![volume("/data", 15)]);
        assert_eq!(assess(&raw).headline, "disk /data 15 % free of 100,0 GB");

        raw.log = Ok(LogUsage {
            total: GB,
            used_percent: 96.0,
        });
        assert_eq!(assess(&raw).headline, "log 96 % used of 1,0 GB");
    }

    // With nothing wrong the pill shows the fullest volume, whatever its place in the list; the
    // volumes are listed by mount point.
    #[test]
    fn the_healthy_headline_is_the_least_free_volume_and_volumes_list_in_order() {
        let mut raw = healthy();
        raw.volumes = Ok(vec![volume("/a", 90), volume("/b", 40), volume("/c", 60)]);
        let health = assess(&raw);

        assert_eq!(health.headline, "disk 40 % free");
        assert_eq!(health.items[1].label, "Disk /a");
        assert_eq!(health.items[3].label, "Disk /c");
    }

    // A server that cannot say where its files live or what was backed up must not hide the other
    // figures, nor invent a disk figure for the pill.
    #[test]
    fn refused_disk_and_backups_leave_the_other_items_and_say_so_in_the_headline() {
        let mut raw = healthy();
        raw.volumes = Err("needs VIEW SERVER STATE".to_owned());
        raw.backups = Err("needs SELECT".to_owned());
        let health = assess(&raw);

        assert_eq!(health.headline, "disk n/a");
        assert_eq!(level_of(&health, "Disk"), Level::Unknown);
        assert_eq!(level_of(&health, "Backups"), Level::Unknown);
        assert_eq!(level_of(&health, "Log"), Level::Ok);
        assert_eq!(level_of(&health, "Recovery model"), Level::Ok);
    }

    // Without a known recovery model a stale log backup cannot be judged, and a database never
    // backed up says "never" instead of a number.
    #[test]
    fn backup_ages_read_as_hours_days_or_never_and_wait_for_the_recovery_model() {
        let mut raw = healthy();
        raw.recovery = Err("needs VIEW ANY DEFINITION".to_owned());
        raw.backups = Ok(Backups {
            full_hours_ago: None,
            log_hours_ago: Some(30),
        });
        let health = assess(&raw);
        let value_of = |label: &str| {
            health
                .items
                .iter()
                .find(|item| item.label == label)
                .map(|item| item.value.clone())
        };
        assert_eq!(value_of("Last full backup").as_deref(), Some("never"));
        assert_eq!(value_of("Last log backup").as_deref(), Some("30 h ago"));
        assert_eq!(level_of(&health, "Last log backup"), Level::Ok);

        raw.backups = Ok(Backups {
            full_hours_ago: Some(72),
            log_hours_ago: Some(1),
        });
        let health = assess(&raw);
        assert_eq!(
            health
                .items
                .iter()
                .find(|item| item.label == "Last full backup")
                .map(|item| item.value.as_str()),
            Some("3 d ago")
        );
    }

    // A database without a full backup, or with one older than 7 days, looked healthy: the item
    // must warn, and a recent one must not.
    #[test]
    fn a_missing_or_week_old_full_backup_is_warn() {
        let level = |full_hours_ago| {
            let mut raw = healthy();
            raw.backups = Ok(Backups {
                full_hours_ago,
                log_hours_ago: Some(1),
            });
            level_of(&assess(&raw), "Last full backup")
        };
        assert_eq!(level(None), Level::Warn);
        assert_eq!(level(Some(7 * 24 + 1)), Level::Warn);
        assert_eq!(level(Some(7 * 24)), Level::Ok);
        assert_eq!(level(Some(5)), Level::Ok);
    }

    // The uptime and an empty volume are shown to the user: a wrong unit step reads as the wrong
    // age, and a volume of size 0 must not divide by zero into a bad level.
    #[test]
    fn uptime_steps_from_minutes_to_hours_to_days_and_an_empty_volume_is_not_bad() {
        let uptime = |seconds: u64| {
            let mut raw = healthy();
            raw.uptime_seconds = Ok(seconds);
            assess(&raw).items[0].value.clone()
        };
        assert_eq!(uptime(59 * 60), "59m");
        assert_eq!(uptime(3 * 3_600 + 5 * 60), "3h 5m");
        assert_eq!(uptime(2 * 86_400 + 4 * 3_600), "2d 4h");

        let mut raw = healthy();
        raw.volumes = Ok(vec![Volume {
            mount: "/empty".to_owned(),
            total: 0,
            free: 0,
        }]);
        assert_eq!(level_of(&assess(&raw), "Disk"), Level::Ok);
    }

    // A figure the login may not read is an item of its own, and the other figures still report.
    #[test]
    fn a_refused_figure_becomes_an_unknown_item_and_the_rest_stay() {
        let mut raw = healthy();
        raw.uptime_seconds = Err("needs VIEW SERVER STATE".to_owned());
        let health = assess(&raw);

        let uptime = &health.items[0];
        assert_eq!(uptime.value, "n/a (needs VIEW SERVER STATE)");
        assert_eq!(uptime.level, Level::Unknown);
        assert_eq!(level_of(&health, "Log"), Level::Ok);
        assert_eq!(health.headline, "disk 72 % free");
    }
}
