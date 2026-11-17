//! Redis replies as result sets: the table a command's reply becomes in the grid.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::time::Instant;

use redis::Value;

use crate::kv::command::{quote_arg, quote_escaped};
use crate::kv::protocol::{KeyCursor, KeyHeader, StreamConsumer, StreamGroup, Ttl};
use crate::model::result::{ColumnMeta, ResultSet};

/// Columns of a flat field/value reply: `HGETALL`, `HSCAN`, `CONFIG GET`, a map.
const FIELD_VALUE: [(&str, &str); 2] = [("field", ""), ("value", "")];
/// Columns of a reply the command asked for with `WITHSCORES`.
const MEMBER_SCORE: [(&str, &str); 2] = [("member", ""), ("score", "float")];
/// Columns of the members of a set.
const MEMBER: [(&str, &str); 1] = [("member", "")];
/// Columns of an `LRANGE` window: the place an element has in the list, then the element.
const INDEX_VALUE: [(&str, &str); 2] = [("index", "int"), ("value", "")];
/// Columns of an array that is not a list window: a 1-based number, then the element.
const NUMBER_VALUE: [(&str, &str); 2] = [("#", "int"), ("value", "")];
/// The column of a stream entry's time, read from the milliseconds its id carries.
const TIME: &str = "time";
/// The column of a stream entry's id.
const ID: &str = "id";

/// Entries one page of a collection holds: the `COUNT` of a scan, the width of an index window.
pub const PAGE_ENTRIES: usize = 1_000;
/// Bytes of a string value one read takes: a longer value is cut to this.
pub const MAX_VALUE_BYTES: u64 = 1 << 20;
/// How [`MAX_VALUE_BYTES`] is named to the user: the cut of a longer value is announced as this much.
pub const MAX_VALUE_LABEL: &str = "1 MiB";
/// Keys one folder table holds: the hashes of the folder its rows come from.
pub const FOLDER_KEYS: usize = 200;
/// Field columns one folder table holds: a hash with more fields than these is cut there.
pub const FOLDER_FIELDS: usize = 100;
/// Hashes one pipeline reads for a folder table.
pub const FOLDER_BATCH: usize = 50;
/// The column a folder table names its key by.
pub const KEY_COLUMN: &str = "key";
/// The column of a folder table that says a hash held more fields than the table shows, and the
/// cell it holds in such a row.
pub const FOLDER_CUT: &str = "…";

/// The reply of `args` as a table: `SLOWLOG GET` one row per entry (`id`, `time`, `duration_us`,
/// `command`, `client`); `CLIENT LIST` one row per client with its `key=value` fields as columns;
/// `INFO commandstats` `command`, `calls`, `usec`, `usec_per_call`; scalars one cell `value`;
/// HGETALL/CONFIG GET pairs `field`,`value`; a `WITHSCORES` reply `member`,`score`; XRANGE `id`,`field`,`value`; an `LRANGE` window `index`,`value`; other arrays `#`,`value`;
/// nested collections as one line of text; nil as a NULL cell. A server error is not shaped here.
pub fn shape(args: &[String], reply: &Value) -> ResultSet {
    match reply {
        Value::ServerError(_) => ResultSet::default(),
        Value::Attribute { data, .. } => shape(args, data),
        Value::BulkString(_) | Value::VerbatimString { .. }
            if arg_is(args, 0, "CLIENT") && arg_is(args, 1, "LIST") =>
        {
            clients_set(&text_of(reply))
        }
        Value::BulkString(_) | Value::VerbatimString { .. }
            if arg_is(args, 0, "INFO") && arg_is(args, 1, "commandstats") =>
        {
            commandstats_set(&text_of(reply))
        }
        Value::Array(items) => array_set(args, items),
        Value::Set(items) => list_set(args, items),
        Value::Map(pairs) => map_set(args, pairs),
        Value::Push { data, .. } => list_set(args, data),
        scalar => one_value_row(scalar),
    }
}

/// The command that reads page `from` of `key`, whose type the server reported as `kind`. `key` is
/// the name the key tree shows, bytes written by `escape_bytes`. Every read is bounded: a scan
/// carries its cursor, an index read its window, a stream its last id. A string reads its length
/// first, its value follows in [`string_read`].
pub fn view_command(key: &str, kind: &str, from: &KeyCursor) -> String {
    page_command(key, kind, from, "")
}

/// The command that reads page `from` of `key`, asking the server to keep only the entries matching
/// `filter` — a glob as Redis reads a `MATCH`, empty for every entry. Only a scan can ask: a window
/// of a list or a zset and a stream range read what they read.
pub fn page_command(key: &str, kind: &str, from: &KeyCursor, filter: &str) -> String {
    let key = quote_escaped(key);
    let last = PAGE_ENTRIES as u64 - 1;
    let matched = if filter.is_empty() {
        String::new()
    } else {
        format!(" MATCH {}", quote_arg(filter))
    };
    match kind.to_ascii_lowercase().as_str() {
        "string" => format!("STRLEN {key}"),
        "hash" => format!(
            "HSCAN {key} {}{matched} COUNT {PAGE_ENTRIES}",
            scan_from(from)
        ),
        "set" => format!(
            "SSCAN {key} {}{matched} COUNT {PAGE_ENTRIES}",
            scan_from(from)
        ),
        "list" => format!(
            "LRANGE {key} {} {}",
            index_from(from),
            index_from(from) + last
        ),
        // a ranking reads top down: `REV` takes the highest score first, and its window indices
        // count from that end, so the first page holds the top of the ranking.
        "zset" => format!(
            "ZRANGE {key} {} {} REV WITHSCORES",
            index_from(from),
            index_from(from) + last
        ),
        "stream" => format!(
            "XREVRANGE {key} {} - COUNT {PAGE_ENTRIES}",
            stream_from(from)
        ),
        _ => format!("TYPE {key}"),
    }
}

/// The command that reads the value of the string `key`: whole up to [`MAX_VALUE_BYTES`], the first
/// [`MAX_VALUE_BYTES`] of it when it is longer.
pub fn string_read(key: &str, size: u64) -> String {
    let key = quote_escaped(key);
    if size <= MAX_VALUE_BYTES {
        format!("GET {key}")
    } else {
        format!("GETRANGE {key} 0 {}", MAX_VALUE_BYTES - 1)
    }
}

/// The command that says how many entries the key of `kind` holds; None for a type that has no
/// count to give, which is every type the tab does not read in pages.
pub fn length_command(key: &str, kind: &str) -> Option<String> {
    let count = match kind.to_ascii_lowercase().as_str() {
        "string" => "STRLEN",
        "hash" => "HLEN",
        "set" => "SCARD",
        "list" => "LLEN",
        "zset" => "ZCARD",
        "stream" => "XLEN",
        _ => return None,
    };
    Some(format!("{count} {}", quote_escaped(key)))
}

/// The command that reads the fields of the hash `key` for a folder table: its first page, `COUNT`
/// the number of field columns that table holds.
pub fn folder_read_command(key: &str) -> String {
    format!("HSCAN {} 0 COUNT {FOLDER_FIELDS}", quote_escaped(key))
}

/// The commands that read the header of `key` as one pipeline, in the order [`key_header`] reads
/// them back: the count of its value when its type has one, then `PTTL`, `MEMORY USAGE` and
/// `OBJECT ENCODING`.
pub fn header_commands(key: &str, kind: &str) -> Vec<String> {
    let quoted = quote_escaped(key);
    let mut lines = length_command(key, kind).into_iter().collect::<Vec<_>>();
    lines.extend([
        format!("PTTL {quoted}"),
        format!("MEMORY USAGE {quoted}"),
        format!("OBJECT ENCODING {quoted}"),
    ]);
    lines
}

/// The read of the consumer groups of a stream key, asked in the pipeline of its header; None for a
/// key that is not a stream.
pub fn groups_command(key: &str, kind: &str) -> Option<String> {
    kind.eq_ignore_ascii_case("stream")
        .then(|| format!("XINFO GROUPS {}", quote_escaped(key)))
}

/// The read of the consumers of one group of a stream key.
pub fn consumers_command(key: &str, group: &str) -> String {
    format!(
        "XINFO CONSUMERS {} {}",
        quote_escaped(key),
        quote_arg(group)
    )
}

/// The header of `key` of `kind` from the replies to [`header_commands`] and, for a stream, the
/// [`groups_command`] that follows them, in that order, stamped with the moment they were read — the
/// clock the TTL countdown runs on. A reply the server refused leaves its figure out, which shows
/// that one pill as `n/a` and leaves the others as the server answered them.
pub fn key_header(key: &str, kind: &str, replies: &[Value]) -> KeyHeader {
    // The count leads the replies only for a type that has one; the three other reads follow it, and
    // a stream ends with the groups that read it.
    let (length, rest) = match (length_command(key, kind).is_some(), replies.split_first()) {
        (true, Some((count, rest))) => (count_of(count), rest),
        _ => (None, replies),
    };
    let (figures, groups) = match groups_command(key, kind) {
        None => (rest, None),
        Some(_) => {
            let (figures, groups) = rest.split_at(rest.len().saturating_sub(1));
            (figures, groups.first())
        }
    };
    KeyHeader {
        key: key.to_owned(),
        kind: kind.to_owned(),
        length,
        ttl: ttl_of(figures.first()),
        memory: figures.get(1).and_then(count_of),
        encoding: encoding_of(figures.get(2)),
        groups: groups.map(stream_groups).unwrap_or_default(),
        read_at: Instant::now(),
    }
}

/// The groups an `XINFO GROUPS` reply names, in the order the server listed them: a server older
/// than 7 says no lag, and a reply that names no group says nothing.
pub fn stream_groups(reply: &Value) -> Vec<StreamGroup> {
    entries_of(reply)
        .iter()
        .filter_map(|entry| {
            let fields = info_fields(entry);
            let field = |wanted: &str| {
                fields
                    .iter()
                    .find(|(name, _)| name == wanted)
                    .map(|(_, value)| *value)
            };
            Some(StreamGroup {
                name: text_of(field("name")?),
                pending: count_of(field("pending")?).unwrap_or_default(),
                consumers: count_of(field("consumers")?).unwrap_or_default(),
                lag: field("lag").and_then(count_of),
            })
        })
        .collect()
}

/// The consumers an `XINFO CONSUMERS` reply names, in the order the server listed them.
pub fn stream_consumers(reply: &Value) -> Vec<StreamConsumer> {
    entries_of(reply)
        .iter()
        .filter_map(|entry| {
            let fields = info_fields(entry);
            let field = |wanted: &str| {
                fields
                    .iter()
                    .find(|(name, _)| name == wanted)
                    .map(|(_, value)| *value)
            };
            Some(StreamConsumer {
                name: text_of(field("name")?),
                pending: count_of(field("pending")?).unwrap_or_default(),
                idle_ms: count_of(field("idle")?).unwrap_or_default(),
            })
        })
        .collect()
}

/// The entries an `XINFO` reply carries behind its outer array.
fn entries_of(reply: &Value) -> &[Value] {
    match reply {
        Value::Array(items) => items.as_slice(),
        Value::Set(items) => items.as_slice(),
        _ => &[],
    }
}

/// The `name value` pairs of one `XINFO` entry: a map as RESP3 sends it, a flat array as RESP2
/// does.
fn info_fields(entry: &Value) -> Vec<(String, &Value)> {
    match entry {
        Value::Map(pairs) => pairs
            .iter()
            .map(|(name, value)| (text_of(name), value))
            .collect(),
        Value::Array(items) => items
            .chunks(2)
            .map(|pair| (text_of(&pair[0]), pair.get(1).unwrap_or(&Value::Nil)))
            .collect(),
        _ => Vec::new(),
    }
}

/// How long a key has left as its `PTTL` reply says it: milliseconds, `-1` for no expiry, and
/// anything else — a refusal, a key that is gone — as no answer.
fn ttl_of(reply: Option<&Value>) -> Ttl {
    match reply {
        Some(Value::Int(ms)) => match u64::try_from(*ms) {
            Ok(left) => Ttl::Left(left),
            Err(_) if *ms == -1 => Ttl::Never,
            Err(_) => Ttl::Unknown,
        },
        _ => Ttl::Unknown,
    }
}

/// The name of the encoding from an `OBJECT ENCODING` reply; None for a refusal or a gone key.
fn encoding_of(reply: Option<&Value>) -> Option<String> {
    match reply? {
        Value::BulkString(bytes) => std::str::from_utf8(bytes).ok().map(str::to_owned),
        Value::SimpleString(text) | Value::VerbatimString { text, .. } => Some(text.clone()),
        _ => None,
    }
}

/// The cursor a scan of `from` continues from; 0 for a first page.
fn scan_from(from: &KeyCursor) -> u64 {
    match from {
        KeyCursor::Scan(cursor) => *cursor,
        _ => 0,
    }
}

/// The index an index window of `from` starts at; 0 for a first page.
fn index_from(from: &KeyCursor) -> u64 {
    match from {
        KeyCursor::Index(index) => *index,
        _ => 0,
    }
}

/// The top of the stream range of `from`: everything above the last entry shown, which the next
/// page starts below.
fn stream_from(from: &KeyCursor) -> String {
    match from {
        KeyCursor::Stream(id) => format!("({id}"),
        _ => "+".to_owned(),
    }
}

/// One row, one `value` cell; a nil reply leaves that cell NULL.
fn one_value_row(value: &Value) -> ResultSet {
    let mut set = ResultSet::new(columns(&[("value", "")]));
    push_cell(&mut set, Some(value));
    set
}

/// The number a length or cursor reply carries: a number, or the digits a cursor is sent as.
pub fn count_of(reply: &Value) -> Option<u64> {
    match reply {
        Value::Int(number) => u64::try_from(*number).ok(),
        Value::BulkString(text) => std::str::from_utf8(text).ok()?.parse().ok(),
        Value::SimpleString(text) => text.parse().ok(),
        _ => None,
    }
}

/// The cursor a `HSCAN` or `SSCAN` reply came back with; 0 when the scan is done. None for a reply
/// that is not a scan page.
pub fn scan_cursor(reply: &Value) -> Option<u64> {
    let Value::Array(items) = reply else {
        return None;
    };
    match items.as_slice() {
        [cursor, Value::Array(_)] => count_of(cursor),
        _ => None,
    }
}

/// How many entries of the key one page reply carries: fields for a hash, members for a set or a
/// zset, elements for a list, entries for a stream.
pub fn page_entries(kind: &str, reply: &Value) -> u64 {
    let kind = kind.to_ascii_lowercase();
    let items = match reply {
        Value::Array(items) if matches!(kind.as_str(), "hash" | "set") => scan_entries(items),
        Value::Array(items) | Value::Set(items) => items.as_slice(),
        _ => return 0,
    };
    let pairs = matches!(kind.as_str(), "hash" | "zset");
    u64::try_from(if pairs { items.len() / 2 } else { items.len() }).unwrap_or(u64::MAX)
}

/// Where the page after this one starts; None when the key is read to its end. A scan stops when
/// its cursor comes back 0, a window when it came back short or reached the count of the key, a
/// stream when it came back short, because the ids below it have no order the app can skip by.
pub fn next_page(
    kind: &str,
    from: &KeyCursor,
    reply: &Value,
    total: Option<u64>,
    entries: u64,
) -> Option<KeyCursor> {
    let full = usize::try_from(entries).is_ok_and(|entries| entries >= PAGE_ENTRIES);
    match kind.to_ascii_lowercase().as_str() {
        "hash" | "set" => match scan_cursor(reply) {
            None | Some(0) => None,
            Some(cursor) => Some(KeyCursor::Scan(cursor)),
        },
        "list" | "zset" => {
            let next = index_from(from) + entries;
            if !full {
                return None;
            }
            total
                .is_none_or(|total| next < total)
                .then_some(KeyCursor::Index(next))
        }
        "stream" => {
            if !full {
                return None;
            }
            page_end_id(reply).map(KeyCursor::Stream)
        }
        _ => None,
    }
}

/// The id of the oldest entry of an `XREVRANGE` reply, which is where the next page starts below;
/// None for a page without entries.
pub fn page_end_id(reply: &Value) -> Option<String> {
    let Value::Array(items) = reply else {
        return None;
    };
    let id = text_of(stream_entry(items.last()?).0);
    (!id.is_empty()).then_some(id)
}

/// An array reply: pairs for HGETALL/HSCAN/CONFIG GET/WITHSCORES, members for SSCAN, stream rows
/// for XRANGE, else a list.
fn array_set(args: &[String], items: &[Value]) -> ResultSet {
    if arg_is(args, 0, "HSCAN") || arg_is(args, 0, "SSCAN") {
        return scan_page_set(args, items);
    }
    if has_arg(args, "WITHSCORES") {
        return pairs_set(args, MEMBER_SCORE, items);
    }
    if arg_is(args, 0, "HGETALL") || (arg_is(args, 0, "CONFIG") && arg_is(args, 1, "GET")) {
        return pairs_set(args, FIELD_VALUE, items);
    }
    if arg_is(args, 0, "SLOWLOG") && arg_is(args, 1, "GET") {
        return slowlog_set(items);
    }
    if arg_is(args, 0, "XRANGE") || arg_is(args, 0, "XREVRANGE") {
        return stream_set(items);
    }
    list_set(args, items)
}

/// `HSCAN` and `SSCAN` nest their entries behind the cursor: a hash page reads as field/value
/// pairs, a set page as its members. The cursor is no row of its own.
fn scan_page_set(args: &[String], items: &[Value]) -> ResultSet {
    let entries = scan_entries(items);
    if arg_is(args, 0, "HSCAN") {
        return pairs_set(args, FIELD_VALUE, entries);
    }
    let mut set = ResultSet::new(columns(&MEMBER));
    for entry in entries {
        push_cell(&mut set, Some(entry));
    }
    set
}

/// The entries a scan reply carries behind its cursor.
fn scan_entries(items: &[Value]) -> &[Value] {
    match items {
        [_, Value::Array(entries)] => entries.as_slice(),
        _ => &[],
    }
}

/// Two-cell rows out of a flat array; a trailing field without a value gets a NULL value.
fn pairs_set(args: &[String], spec: [(&str, &str); 2], items: &[Value]) -> ResultSet {
    let mut set = ResultSet::new(columns(&spec));
    for pair in items.chunks(2) {
        push_cell(&mut set, Some(&pair[0]));
        push_value_cell(&mut set, args, Some(&pair[0]), pair.get(1));
    }
    set
}

/// The value cell of a field: `***` for a `CONFIG GET` secret, else the value.
fn push_value_cell(
    set: &mut ResultSet,
    args: &[String],
    field: Option<&Value>,
    value: Option<&Value>,
) {
    if is_config_get(args)
        && value.is_some_and(|value| *value != Value::Nil)
        && field.is_some_and(is_secret_field)
    {
        let _ = set.push_cell(|out| {
            out.push_str("***");
            true
        });
    } else {
        push_cell(set, value);
    }
}

/// Whether `args` is `CONFIG GET`.
fn is_config_get(args: &[String]) -> bool {
    arg_is(args, 0, "CONFIG") && arg_is(args, 1, "GET")
}

/// Whether a config parameter holds a secret: `requirepass`, `masterauth`, anything with `password`.
fn is_secret_field(field: &Value) -> bool {
    let name = text_of(field).to_ascii_lowercase();
    name == "requirepass" || name == "masterauth" || name.contains("password")
}

/// A map reply is pairs whatever the command was; `WITHSCORES` still decides the column names.
fn map_set(args: &[String], pairs: &[(Value, Value)]) -> ResultSet {
    let spec = if has_arg(args, "WITHSCORES") {
        MEMBER_SCORE
    } else {
        FIELD_VALUE
    };
    let mut set = ResultSet::new(columns(&spec));
    for (key, value) in pairs {
        push_cell(&mut set, Some(key));
        push_value_cell(&mut set, args, Some(key), Some(value));
    }
    set
}

/// A plain list: a 1-based `#` and the value. An `LRANGE` window is the list itself: its first
/// column names the place an element has in the list, counted from 0 as Redis counts it, and a
/// second page continues the first instead of counting from 0 again.
fn list_set(args: &[String], items: &[Value]) -> ResultSet {
    let (spec, first) = if arg_is(args, 0, "LRANGE") {
        (
            &INDEX_VALUE[..],
            args.get(2)
                .and_then(|arg| arg.parse::<u64>().ok())
                .unwrap_or(0),
        )
    } else {
        (&NUMBER_VALUE[..], 1)
    };
    let mut set = ResultSet::new(columns(spec));
    for (index, item) in items.iter().enumerate() {
        let number = first + index as u64;
        let _ = set.push_cell(|out| {
            let _ = write!(out, "{number}");
            true
        });
        push_cell(&mut set, Some(item));
    }
    set
}

/// `SLOWLOG GET`: entries `[id, unix seconds, microseconds, [argument, …], client address, name]`.
fn slowlog_set(entries: &[Value]) -> ResultSet {
    let mut set = ResultSet::new(columns(&[
        ("id", "int"),
        ("time", ""),
        ("duration_us", "int"),
        ("command", ""),
        ("client", ""),
    ]));
    for entry in entries {
        let parts: &[Value] = match entry {
            Value::Array(parts) => parts,
            _ => &[],
        };
        push_cell(&mut set, parts.first());
        let stamp = match parts.get(1) {
            Some(Value::Int(seconds)) => chrono::DateTime::from_timestamp(*seconds, 0),
            _ => None,
        };
        let _ = set.push_cell(|out| {
            stamp.is_some_and(|stamp| write!(out, "{}", stamp.format("%Y-%m-%d %H:%M:%S")).is_ok())
        });
        push_cell(&mut set, parts.get(2));
        let _ = set.push_cell(|out| match parts.get(3) {
            Some(Value::Array(words)) => {
                for (index, word) in words.iter().enumerate() {
                    if index > 0 {
                        out.push(' ');
                    }
                    write_nested(out, word);
                }
                true
            }
            _ => false,
        });
        let _ = set.push_cell(|out| {
            if !parts.get(4).is_some_and(|addr| write_value(out, addr)) {
                return false;
            }
            if let Some(Value::BulkString(name)) = parts.get(5)
                && !name.is_empty()
            {
                out.push_str(" (");
                write_bytes(out, name);
                out.push(')');
            }
            true
        });
    }
    set
}

/// `CLIENT LIST`: one line per client of `key=value` fields; the columns are the keys in the order
/// they first appear, a client without a key gets a NULL cell.
fn clients_set(text: &str) -> ResultSet {
    let mut keys: Vec<&str> = Vec::new();
    let mut rows: Vec<Vec<(&str, &str)>> = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<(&str, &str)> = line
            .split(' ')
            .filter_map(|field| field.split_once('='))
            .collect();
        for (key, _) in &fields {
            if !keys.contains(key) {
                keys.push(key);
            }
        }
        rows.push(fields);
    }
    let spec: Vec<(&str, &str)> = keys.iter().map(|key| (*key, "")).collect();
    let mut set = ResultSet::new(columns(&spec));
    for fields in &rows {
        for key in &keys {
            let value = fields
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| *value);
            let _ = set.push_cell(|out| {
                value.is_some_and(|value| {
                    out.push_str(value);
                    true
                })
            });
        }
    }
    set
}

/// `INFO commandstats`: lines `cmdstat_<name>:calls=…,usec=…,usec_per_call=…`.
fn commandstats_set(text: &str) -> ResultSet {
    let mut set = ResultSet::new(columns(&[
        ("command", ""),
        ("calls", "int"),
        ("usec", "int"),
        ("usec_per_call", "float"),
    ]));
    for line in text.lines() {
        let Some((name, stats)) = line
            .trim()
            .strip_prefix("cmdstat_")
            .and_then(|rest| rest.split_once(':'))
        else {
            continue;
        };
        let field = |wanted: &str| {
            stats
                .split(',')
                .filter_map(|pair| pair.split_once('='))
                .find(|(key, _)| *key == wanted)
                .map(|(_, value)| value)
        };
        let _ = set.push_cell(|out| {
            out.push_str(name);
            true
        });
        for wanted in ["calls", "usec", "usec_per_call"] {
            let value = field(wanted);
            let _ = set.push_cell(|out| {
                value.is_some_and(|value| {
                    out.push_str(value);
                    true
                })
            });
        }
    }
    set
}

/// The text of a string reply, bytes that are not UTF-8 as escapes.
fn text_of(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value);
    out
}

/// The entries of an `XREVRANGE` page as the timeline of a stream key: one row per entry, its time
/// from the milliseconds its id carries, its id, then every field name the page holds in the order
/// they first appear. An entry without one of those fields leaves its cell empty rather than
/// shifting the fields it does hold.
pub fn timeline(reply: &Value) -> ResultSet {
    let entries = entries_of(reply);
    let mut fields: Vec<String> = Vec::new();
    for entry in entries {
        for pair in stream_entry(entry).1.chunks(2) {
            let name = text_of(&pair[0]);
            if !fields.contains(&name) {
                fields.push(name);
            }
        }
    }
    let mut spec: Vec<(&str, &str)> = vec![(TIME, ""), (ID, "")];
    spec.extend(fields.iter().map(|name| (name.as_str(), "")));
    let mut set = ResultSet::new(columns(&spec));
    for entry in entries {
        let (id, pairs) = stream_entry(entry);
        let id = text_of(id);
        let _ = set.push_cell(|out| write_time(out, &id));
        let _ = set.push_cell(|out| {
            out.push_str(&id);
            true
        });
        for name in &fields {
            let value = pairs
                .chunks(2)
                .find(|pair| text_of(&pair[0]) == *name)
                .and_then(|pair| pair.get(1));
            push_cell(&mut set, value);
        }
    }
    set
}

/// The keys a folder table reads: at most [`FOLDER_KEYS`] of them in the order they are given, cut
/// into the batches of at most [`FOLDER_BATCH`] that each go out as one pipeline.
pub fn folder_batches(keys: &[String]) -> Vec<&[String]> {
    keys[..keys.len().min(FOLDER_KEYS)]
        .chunks(FOLDER_BATCH)
        .collect()
}

/// The hashes `keys` as one table: one row per key, the column [`KEY_COLUMN`] and every field name
/// the keys hold in the order they first appear. A hash with more fields than [`FOLDER_FIELDS`] is
/// cut there and gets the [`FOLDER_CUT`] cell, as does one whose scan says more fields follow; a key
/// that answered nothing keeps its row with empty cells.
pub fn folder_table(keys: &[String], replies: &[Value]) -> ResultSet {
    let held: Vec<HashPage<'_>> = replies.iter().map(folder_fields).collect();
    let mut names: Vec<&str> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for (fields, _) in &held {
        for (name, _) in fields.iter().take(FOLDER_FIELDS) {
            if seen.insert(name.as_str()) {
                names.push(name.as_str());
            }
        }
    }
    let row_cut: Vec<bool> = held
        .iter()
        .map(|(fields, more)| *more || fields.len() > FOLDER_FIELDS)
        .collect();
    let truncated = row_cut.iter().any(|cut| *cut);

    let mut spec: Vec<(&str, &str)> = Vec::with_capacity(names.len() + 2);
    spec.push((KEY_COLUMN, ""));
    spec.extend(names.iter().copied().map(|name| (name, "")));
    if truncated {
        spec.push((FOLDER_CUT, ""));
    }
    let mut set = ResultSet::new(columns(&spec));
    for (row, (key, (fields, _))) in keys.iter().zip(&held).enumerate() {
        let _ = set.push_cell(|out| {
            out.push_str(key);
            true
        });
        // one lookup per cell: at its caps the table is 200 rows of 100 columns, and looking every
        // cell up in the fields of its own hash walks two million names
        let by_name: HashMap<&str, Option<&Value>> = fields
            .iter()
            .map(|(name, value)| (name.as_str(), *value))
            .collect();
        for name in &names {
            push_cell(&mut set, by_name.get(name).copied().flatten());
        }
        if truncated {
            let cut = row_cut[row];
            let _ = set.push_cell(|out| {
                out.push_str(FOLDER_CUT);
                cut
            });
        }
    }
    set
}

/// One hash page of a folder table: the field names in the order the reply holds them with their
/// values beside them, and whether the scan says more fields follow.
type HashPage<'a> = (Vec<(String, Option<&'a Value>)>, bool);

/// The fields of one `HSCAN` reply, as a [`HashPage`] reads them.
fn folder_fields(reply: &Value) -> HashPage<'_> {
    let Value::Array(items) = reply else {
        return (Vec::new(), false);
    };
    let more = scan_cursor(reply).is_some_and(|cursor| cursor != 0);
    let fields = scan_entries(items)
        .chunks(2)
        .map(|pair| (text_of(&pair[0]), pair.get(1)))
        .collect();
    (fields, more)
}

/// The time cell of a stream entry: the milliseconds its `ms-seq` id carries, as a local
/// `2026-11-17 09:12:30.120`; false, an empty cell, for an id that carries no time.
fn write_time(out: &mut String, id: &str) -> bool {
    let Some(ms) = id.split('-').next().and_then(|ms| ms.parse::<i64>().ok()) else {
        return false;
    };
    let Some(stamp) = chrono::DateTime::from_timestamp(
        ms.div_euclid(1_000),
        u32::try_from(ms.rem_euclid(1_000) * 1_000_000).unwrap_or_default(),
    ) else {
        return false;
    };
    write!(
        out,
        "{}",
        stamp
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S%.3f")
    )
    .is_ok()
}

/// XRANGE/XREVRANGE: every entry `[id, [field, value, …]]` gives one row per field.
fn stream_set(entries: &[Value]) -> ResultSet {
    let mut set = ResultSet::new(columns(&[("id", ""), ("field", ""), ("value", "")]));
    for entry in entries {
        let (id, fields) = stream_entry(entry);
        if fields.is_empty() {
            push_cell(&mut set, Some(id));
            push_cell(&mut set, None);
            push_cell(&mut set, None);
        } else {
            for pair in fields.chunks(2) {
                push_cell(&mut set, Some(id));
                push_cell(&mut set, Some(&pair[0]));
                push_cell(&mut set, pair.get(1));
            }
        }
    }
    set
}

/// The id and the flat list of fields of one stream entry.
fn stream_entry(entry: &Value) -> (&Value, &[Value]) {
    match entry {
        Value::Array(parts) if !parts.is_empty() => match &parts[1..] {
            [Value::Array(fields), ..] => (&parts[0], fields),
            fields => (&parts[0], fields),
        },
        other => (other, &[]),
    }
}

/// Appends one cell; NULL when the value is not there or is nil.
fn push_cell(set: &mut ResultSet, value: Option<&Value>) {
    let _ = set.push_cell(|out| value.is_some_and(|value| write_value(out, value)));
}

/// The text of a reply value as a cell; false for nil, which leaves the cell empty.
fn write_value(out: &mut String, value: &Value) -> bool {
    match value {
        Value::Nil => false,
        Value::Okay => {
            out.push_str("OK");
            true
        }
        Value::Int(number) => {
            let _ = write!(out, "{number}");
            true
        }
        Value::Double(number) => {
            let _ = write!(out, "{number}");
            true
        }
        Value::Boolean(flag) => {
            let _ = write!(out, "{}", u8::from(*flag));
            true
        }
        Value::SimpleString(text) | Value::VerbatimString { text, .. } => {
            out.push_str(text);
            true
        }
        Value::BulkString(bytes) | Value::BigNumber(bytes) => {
            write_bytes(out, bytes);
            true
        }
        Value::Array(items) | Value::Set(items) | Value::Push { data: items, .. } => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_nested(out, item);
            }
            out.push(']');
            true
        }
        Value::Map(pairs) => {
            out.push('[');
            for (index, (key, value)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_nested(out, key);
                out.push_str(": ");
                write_nested(out, value);
            }
            out.push(']');
            true
        }
        Value::Attribute { data, .. } => write_value(out, data),
        Value::ServerError(error) => {
            out.push_str(&error.to_string());
            true
        }
        // A reply kind this version of the driver does not name yet still reaches the grid as text.
        other => {
            let _ = write!(out, "{other:?}");
            true
        }
    }
}

/// A value inside a line of text: nil has no cell to be NULL in, so it is written out.
fn write_nested(out: &mut String, value: &Value) {
    if !write_value(out, value) {
        out.push_str("(nil)");
    }
}

/// Valid UTF-8 as it is; otherwise every byte that is not printable ASCII as `\xHH`.
fn write_bytes(out: &mut String, bytes: &[u8]) {
    if let Ok(text) = std::str::from_utf8(bytes) {
        out.push_str(text);
        return;
    }
    for byte in bytes {
        if (0x20..0x7f).contains(byte) {
            out.push(*byte as char);
        } else {
            let _ = write!(out, "\\x{byte:02x}");
        }
    }
}

/// Columns from `(name, type_name)` pairs; the type name is what the grid sorts a column as.
fn columns(spec: &[(&str, &str)]) -> Vec<ColumnMeta> {
    spec.iter()
        .map(|(name, type_name)| ColumnMeta {
            name: (*name).to_owned(),
            type_name: (*type_name).to_owned(),
        })
        .collect()
}

/// `args[index]` is `word`, ignoring case.
fn arg_is(args: &[String], index: usize, word: &str) -> bool {
    args.get(index)
        .is_some_and(|arg| arg.eq_ignore_ascii_case(word))
}

/// Any argument after the command and its key is `word`, ignoring case.
fn has_arg(args: &[String], word: &str) -> bool {
    args.iter()
        .skip(2)
        .any(|arg| arg.eq_ignore_ascii_case(word))
}

#[cfg(test)]
mod tests {
    use super::{
        FOLDER_BATCH, FOLDER_CUT, FOLDER_FIELDS, FOLDER_KEYS, MAX_VALUE_BYTES, PAGE_ENTRIES,
        consumers_command, folder_batches, folder_read_command, folder_table, groups_command,
        header_commands, key_header, length_command, next_page, page_command, page_end_id,
        page_entries, scan_cursor, shape, stream_consumers, stream_groups, string_read, timeline,
        view_command,
    };
    use crate::kv::command::{escape_bytes, parse_line};
    use crate::kv::protocol::{KeyCursor, StreamConsumer, StreamGroup, Ttl};
    use crate::model::result::ResultSet;
    use redis::Value;

    /// The arguments of a command line, as the worker would hand them to `shape`.
    fn args(line: &str) -> Vec<String> {
        crate::kv::command::words(&parse_line(line).unwrap())
    }

    /// A bulk string, the form Redis sends most values in.
    fn bulk(text: &str) -> Value {
        Value::BulkString(text.as_bytes().to_vec())
    }

    /// A server error reply: what a pipeline hands back for one command the login may not run.
    fn refused(reason: &str) -> Value {
        redis::parse_redis_value(format!("-NOPERM {reason}\r\n").as_bytes()).unwrap()
    }

    /// Every cell of `set`, row by row; `None` is a NULL cell.
    fn rows(set: &ResultSet) -> Vec<Vec<Option<&str>>> {
        (0..set.row_count())
            .map(|row| {
                (0..set.columns().len())
                    .map(|col| set.cell(row, col))
                    .collect()
            })
            .collect()
    }

    /// Column names of `set`.
    fn names(set: &ResultSet) -> Vec<&str> {
        set.columns().iter().map(|c| c.name.as_str()).collect()
    }

    // A nil reply is one NULL cell, not an empty table: the user sees that the key has no value.
    #[test]
    fn a_nil_reply_is_one_null_cell() {
        let set = shape(&args("GET missing"), &Value::Nil);
        assert_eq!(names(&set), ["value"]);
        assert_eq!(rows(&set), [vec![None]]);
    }

    // Every scalar reply lands in one `value` cell, a bool as 1/0 and OK as the word the server sent.
    #[test]
    fn scalar_replies_fill_one_value_cell() {
        let cases = [
            (bulk("hello"), "hello"),
            (Value::SimpleString("PONG".to_owned()), "PONG"),
            (Value::Okay, "OK"),
            (Value::Int(-7), "-7"),
            (Value::Double(1.5), "1.5"),
            (Value::Boolean(true), "1"),
            (Value::Boolean(false), "0"),
            (
                Value::VerbatimString {
                    format: redis::VerbatimFormat::Markdown,
                    text: "# help".to_owned(),
                },
                "# help",
            ),
            (
                Value::BigNumber(b"12345678901234567890".to_vec()),
                "12345678901234567890",
            ),
        ];
        for (reply, expected) in &cases {
            let set = shape(&args("GET k"), reply);
            assert_eq!(names(&set), ["value"], "{reply:?}");
            assert_eq!(rows(&set), [vec![Some(*expected)]], "{reply:?}");
        }
    }

    // HGETALL comes back flat on RESP2 and as a map on RESP3; both read as the same field/value rows.
    #[test]
    fn hgetall_reads_as_fields_and_values() {
        let flat = Value::Array(vec![bulk("a"), bulk("1"), bulk("b"), bulk("2")]);
        let map = Value::Map(vec![(bulk("a"), bulk("1")), (bulk("b"), bulk("2"))]);
        for reply in [&flat, &map] {
            let set = shape(&args("HGETALL h"), reply);
            assert_eq!(names(&set), ["field", "value"], "{reply:?}");
            assert_eq!(
                rows(&set),
                [vec![Some("a"), Some("1")], vec![Some("b"), Some("2")]],
                "{reply:?}"
            );
        }
    }

    // CONFIG GET is a two-word command whose reply is a flat pair array as well.
    #[test]
    fn config_get_reads_as_fields_and_values() {
        let reply = Value::Array(vec![bulk("maxmemory"), bulk("0")]);
        let set = shape(&args("CONFIG GET maxmemory"), &reply);
        assert_eq!(names(&set), ["field", "value"]);
        assert_eq!(rows(&set), [vec![Some("maxmemory"), Some("0")]]);
    }

    // A password in the grid is a password on a screen share: every secret parameter reads `***`, in
    // an array reply and in a RESP3 map, while a plain parameter keeps its value.
    #[test]
    fn config_get_masks_secret_parameters() {
        let pairs = [
            ("requirepass", "secret"),
            ("MasterAuth", "secret"),
            ("tls-key-file-password", "secret"),
            ("maxmemory", "0"),
        ];
        let array = Value::Array(pairs.iter().flat_map(|(k, v)| [bulk(k), bulk(v)]).collect());
        let map = Value::Map(pairs.iter().map(|(k, v)| (bulk(k), bulk(v))).collect());
        for reply in [array, map] {
            let set = shape(&args("CONFIG GET *"), &reply);
            assert_eq!(
                rows(&set),
                [
                    vec![Some("requirepass"), Some("***")],
                    vec![Some("MasterAuth"), Some("***")],
                    vec![Some("tls-key-file-password"), Some("***")],
                    vec![Some("maxmemory"), Some("0")],
                ],
                "{reply:?}"
            );
        }
    }

    // The mask belongs to `CONFIG GET`: a hash field named `password` is the user's data and keeps
    // its value, and a nil parameter stays NULL instead of reading as a hidden secret.
    #[test]
    fn only_config_get_masks_and_a_nil_value_stays_null() {
        let hash = Value::Array(vec![bulk("password"), bulk("hunter")]);
        let set = shape(&args("HGETALL user:1"), &hash);
        assert_eq!(rows(&set), [vec![Some("password"), Some("hunter")]]);

        let nil = Value::Array(vec![bulk("requirepass"), Value::Nil]);
        let set = shape(&args("CONFIG GET requirepass"), &nil);
        assert_eq!(rows(&set), [vec![Some("requirepass"), None]]);
    }

    // `WITHSCORES` is what makes a reply member/score, whatever case the argument is typed in.
    #[test]
    fn a_withscores_argument_reads_as_members_and_scores() {
        let reply = Value::Array(vec![bulk("one"), Value::Double(1.5)]);
        let set = shape(&args("ZRANGE z 0 10 withscores"), &reply);
        assert_eq!(names(&set), ["member", "score"]);
        assert_eq!(rows(&set), [vec![Some("one"), Some("1.5")]]);
    }

    // A key that happens to be named WITHSCORES must not relay a plain list into member/score columns.
    #[test]
    fn a_key_named_withscores_keeps_a_list_a_list() {
        let reply = Value::Array(vec![bulk("a"), bulk("b")]);
        let set = shape(&args("LRANGE WITHSCORES 0 10"), &reply);
        assert_eq!(names(&set), ["index", "value"]);
    }

    // XRANGE nests `[id, [field, value, …]]`: every field gets its own row, carrying the id.
    #[test]
    fn xrange_gives_every_field_its_own_row() {
        let reply = Value::Array(vec![
            Value::Array(vec![
                bulk("1-0"),
                Value::Array(vec![bulk("f1"), bulk("v1"), bulk("f2"), bulk("v2")]),
            ]),
            Value::Array(vec![
                bulk("2-0"),
                Value::Array(vec![bulk("f1"), Value::Nil]),
            ]),
        ]);
        let set = shape(&args("XRANGE s - +"), &reply);
        assert_eq!(names(&set), ["id", "field", "value"]);
        assert_eq!(
            rows(&set),
            [
                vec![Some("1-0"), Some("f1"), Some("v1")],
                vec![Some("1-0"), Some("f2"), Some("v2")],
                vec![Some("2-0"), Some("f1"), None],
            ]
        );
    }

    // An odd number of paired values keeps the trailing field with a NULL value instead of dropping it.
    #[test]
    fn a_trailing_field_without_a_value_keeps_its_row() {
        let reply = Value::Array(vec![bulk("a"), bulk("1"), bulk("b")]);
        let set = shape(&args("HGETALL h"), &reply);
        assert_eq!(
            rows(&set),
            [vec![Some("a"), Some("1")], vec![Some("b"), None]]
        );
    }

    // Any other array and a set are a list: the row number starts at 1, not 0.
    #[test]
    fn other_arrays_and_sets_are_numbered_from_one() {
        let set = shape(
            &args("SINTER a b"),
            &Value::Array(vec![bulk("x"), Value::Int(2)]),
        );
        assert_eq!(names(&set), ["#", "value"]);
        assert_eq!(
            rows(&set),
            [vec![Some("1"), Some("x")], vec![Some("2"), Some("2")]]
        );
        let set = shape(&args("SMEMBERS s"), &Value::Set(vec![bulk("only")]));
        assert_eq!(rows(&set), [vec![Some("1"), Some("only")]]);
    }

    // A nested collection is one line of text in its parent's row, and a nil in it is spelled out.
    #[test]
    fn a_nested_array_becomes_one_line_of_text() {
        let reply = Value::Array(vec![
            Value::Array(vec![bulk("a"), Value::Int(2)]),
            Value::Array(vec![bulk("a"), Value::Nil]),
        ]);
        let set = shape(&args("SINTER a b"), &reply);
        assert_eq!(
            rows(&set),
            [
                vec![Some("1"), Some("[a, 2]")],
                vec![Some("2"), Some("[a, (nil)]")],
            ]
        );
    }

    // Bytes that are not UTF-8 are shown as escapes, printable ASCII stays readable, and a valid
    // string with non-ASCII characters is shown as it is.
    #[test]
    fn bytes_that_are_not_utf8_show_hex_escapes() {
        let reply = Value::BulkString(vec![0xff, b'a', 0x00, 0xc3, b'(', b'b']);
        let set = shape(&args("GET k"), &reply);
        assert_eq!(rows(&set), [vec![Some("\\xffa\\x00\\xc3(b")]]);

        let set = shape(&args("GET k"), &bulk("café ✓"));
        assert_eq!(rows(&set), [vec![Some("café ✓")]]);
    }

    // A server error is the worker's to report: shaping it would hide it in a table of rows.
    #[test]
    fn an_error_reply_is_not_shaped() {
        let reply = redis::parse_redis_value(b"-ERR wrong number of arguments\r\n").unwrap();
        assert!(matches!(reply, Value::ServerError(_)), "{reply:?}");
        let set = shape(&args("GET"), &reply);
        assert!(set.columns().is_empty());
        assert_eq!(set.row_count(), 0);
    }

    // SLOWLOG GET nests the command as an array and the time as unix seconds: the user reads one
    // command line and a date, and a client name only when the client set one.
    #[test]
    fn slowlog_entries_read_as_rows() {
        let reply = Value::Array(vec![
            Value::Array(vec![
                Value::Int(7),
                Value::Int(1_700_000_000),
                Value::Int(12_345),
                Value::Array(vec![bulk("KEYS"), bulk("*")]),
                bulk("127.0.0.1:5000"),
                bulk("app"),
            ]),
            Value::Array(vec![
                Value::Int(6),
                Value::Int(0),
                Value::Int(10),
                Value::Array(vec![bulk("GET"), bulk("k")]),
                bulk("127.0.0.1:5001"),
                bulk(""),
            ]),
        ]);
        let set = shape(&args("SLOWLOG GET 10"), &reply);
        assert_eq!(
            names(&set),
            ["id", "time", "duration_us", "command", "client"]
        );
        assert_eq!(
            rows(&set),
            [
                vec![
                    Some("7"),
                    Some("2023-11-14 22:13:20"),
                    Some("12345"),
                    Some("KEYS *"),
                    Some("127.0.0.1:5000 (app)"),
                ],
                vec![
                    Some("6"),
                    Some("1970-01-01 00:00:00"),
                    Some("10"),
                    Some("GET k"),
                    Some("127.0.0.1:5001"),
                ],
            ]
        );
    }

    // A pre-4.0 entry has no client, an out-of-range time or a non-array command is not a date or a
    // command line, and an empty log is a header with no rows: none may panic or invent a cell.
    #[test]
    fn slowlog_entries_with_missing_parts_keep_null_cells() {
        let short = Value::Array(vec![Value::Array(vec![
            Value::Int(1),
            Value::Int(i64::MAX),
            Value::Int(5),
            bulk("not-an-array"),
        ])]);
        let set = shape(&args("SLOWLOG GET"), &short);
        assert_eq!(rows(&set), [vec![Some("1"), None, Some("5"), None, None]]);
        let set = shape(&args("SLOWLOG GET"), &Value::Array(vec![]));
        assert_eq!(names(&set).len(), 5);
        assert_eq!(set.row_count(), 0);
    }

    // CLIENT LIST is one text line per client; clients with different field sets (older servers,
    // modules) must still line up under the same column, with NULL where a client has no such field.
    #[test]
    fn client_list_gives_each_client_a_row_of_its_fields() {
        let reply =
            bulk("id=3 addr=1.2.3.4:5 name= cmd=client|list\nid=4 addr=1.2.3.4:6 lib-name=x\n");
        let set = shape(&args("CLIENT LIST"), &reply);
        assert_eq!(names(&set), ["id", "addr", "name", "cmd", "lib-name"]);
        assert_eq!(
            rows(&set),
            [
                vec![
                    Some("3"),
                    Some("1.2.3.4:5"),
                    Some(""),
                    Some("client|list"),
                    None
                ],
                vec![Some("4"), Some("1.2.3.4:6"), None, None, Some("x")],
            ]
        );
    }

    // INFO commandstats names commands `cmdstat_<name>`; a command like `client|list` keeps its pipe,
    // and the section header line is no row.
    #[test]
    fn commandstats_gives_a_row_per_command() {
        let reply = Value::VerbatimString {
            format: redis::VerbatimFormat::Text,
            text: "# Commandstats\r\ncmdstat_get:calls=10,usec=50,usec_per_call=5.00,rejected_calls=0,failed_calls=0\r\ncmdstat_client|list:calls=2,usec=9,usec_per_call=4.50\r\n".to_owned(),
        };
        let set = shape(&args("INFO commandstats"), &reply);
        assert_eq!(names(&set), ["command", "calls", "usec", "usec_per_call"]);
        assert_eq!(
            rows(&set),
            [
                vec![Some("get"), Some("10"), Some("50"), Some("5.00")],
                vec![Some("client|list"), Some("2"), Some("9"), Some("4.50")],
            ]
        );
    }

    // RESP2 sends INFO as a bulk string, the section name is typed in any case, and a value with
    // `=` in it stays whole.
    #[test]
    fn bulk_replies_and_lowercase_arguments_shape_too() {
        let stats = shape(
            &args("info CommandStats"),
            &bulk("# Commandstats\r\ncmdstat_get:calls=1,usec=2\r\n"),
        );
        assert_eq!(
            rows(&stats),
            [vec![Some("get"), Some("1"), Some("2"), None]]
        );
        let clients = shape(&args("client list"), &bulk("id=1 name=a=b\n"));
        assert_eq!(rows(&clients), [vec![Some("1"), Some("a=b")]]);
        assert_eq!(shape(&args("CLIENT LIST"), &bulk("")).row_count(), 0);
    }

    // Every TYPE has its own bounded read; a type this app does not know asks for TYPE instead of a
    // wrong command, and no type reads a whole collection at once.
    #[test]
    fn view_command_reads_each_type_in_pages() {
        let cases = [
            ("string", "STRLEN k"),
            ("hash", "HSCAN k 0 COUNT 1000"),
            ("list", "LRANGE k 0 999"),
            ("set", "SSCAN k 0 COUNT 1000"),
            ("zset", "ZRANGE k 0 999 REV WITHSCORES"),
            ("stream", "XREVRANGE k + - COUNT 1000"),
            ("none", "TYPE k"),
            ("unknown", "TYPE k"),
        ];
        for (kind, expected) in &cases {
            assert_eq!(view_command("k", kind, &KeyCursor::Start), *expected);
        }
    }

    // A second page continues where the page before stopped: a scan that always asks for cursor 0
    // shows the same thousand entries for ever, and a window that starts over hides the rest.
    #[test]
    fn a_next_page_continues_from_the_cursor_the_page_left() {
        assert_eq!(
            view_command("k", "hash", &KeyCursor::Scan(17)),
            "HSCAN k 17 COUNT 1000"
        );
        assert_eq!(
            view_command("k", "set", &KeyCursor::Scan(17)),
            "SSCAN k 17 COUNT 1000"
        );
        assert_eq!(
            view_command("k", "list", &KeyCursor::Index(2_000)),
            "LRANGE k 2000 2999"
        );
        assert_eq!(
            view_command("k", "zset", &KeyCursor::Index(2_000)),
            "ZRANGE k 2000 2999 REV WITHSCORES"
        );
        assert_eq!(
            view_command("k", "stream", &KeyCursor::Stream("5-2".to_owned())),
            "XREVRANGE k (5-2 - COUNT 1000"
        );
    }

    // A filter narrows the key where the entries are: filtering the members of the page on screen
    // locally misses the ones the scan only reaches two pages later, and a pattern with a space in
    // it has to stay one argument, as does a key with a space in its name.
    #[test]
    fn a_filtered_page_asks_the_server_to_match_it() {
        assert_eq!(
            page_command("k", "set", &KeyCursor::Start, "sess-a*"),
            "SSCAN k 0 MATCH \"sess-a*\" COUNT 1000"
        );
        assert_eq!(
            page_command("k", "hash", &KeyCursor::Scan(17), "city:*"),
            "HSCAN k 17 MATCH \"city:*\" COUNT 1000"
        );
        assert_eq!(
            page_command("a b", "set", &KeyCursor::Start, "two words"),
            "SSCAN \"a b\" 0 MATCH \"two words\" COUNT 1000"
        );
        // a window has nothing to match against, so a filter never turns it into another command
        assert_eq!(
            page_command("k", "list", &KeyCursor::Start, "x*"),
            "LRANGE k 0 999"
        );
        assert_eq!(
            page_command("k", "set", &KeyCursor::Start, ""),
            "SSCAN k 0 COUNT 1000"
        );
        // the glob stays one argument however the server would read its bytes: a quote, a backslash
        // and a letter outside ASCII all survive the round trip
        assert_eq!(
            page_command("k", "set", &KeyCursor::Start, "a\"b\\*"),
            "SSCAN k 0 MATCH \"a\\\"b\\\\*\" COUNT 1000"
        );
        assert_eq!(
            page_command("k", "set", &KeyCursor::Start, "sél*"),
            "SSCAN k 0 MATCH \"sél*\" COUNT 1000"
        );
    }

    // A gigabyte string read whole blocks the server and the UI with it: the value is read up to
    // 1 MiB, and only a value that fits is asked for whole.
    #[test]
    fn a_string_value_is_read_up_to_one_mebyte() {
        assert_eq!(string_read("k", 0), "GET k");
        assert_eq!(string_read("k", MAX_VALUE_BYTES), "GET k");
        assert_eq!(
            string_read("k", MAX_VALUE_BYTES + 1),
            "GETRANGE k 0 1048575"
        );
    }

    // The count of every type is what the status line divides the shown entries by; a type read in
    // one go has none to give.
    #[test]
    fn length_command_names_the_count_of_every_type_read_in_pages() {
        let cases = [
            ("string", "STRLEN k"),
            ("hash", "HLEN k"),
            ("set", "SCARD k"),
            ("list", "LLEN k"),
            ("zset", "ZCARD k"),
            ("stream", "XLEN k"),
        ];
        for (kind, expected) in &cases {
            assert_eq!(length_command("k", kind).as_deref(), Some(*expected));
        }
        assert_eq!(length_command("k", "unknown"), None);
    }

    // The header commands and the read that parses their replies have to agree on the order: for a
    // type with no count to give there is no count command, so replies read at a fixed offset put
    // the expiry in the length and the weight in the TTL.
    #[test]
    fn the_header_replies_are_read_in_the_order_they_are_asked_for() {
        assert_eq!(
            header_commands("k", "hash"),
            ["HLEN k", "PTTL k", "MEMORY USAGE k", "OBJECT ENCODING k"]
        );
        assert_eq!(
            header_commands("k", ""),
            ["PTTL k", "MEMORY USAGE k", "OBJECT ENCODING k"],
            "a type with no count asks for no count"
        );

        let header = key_header("k", "", &[Value::Int(-1), Value::Int(64), bulk("embstr")]);
        assert_eq!(header.length, None, "an unknown kind has no count");
        assert_eq!(header.ttl, Ttl::Never, "-1 is no expiry, not a countdown");
        assert_eq!(header.memory, Some(64));
        assert_eq!(header.encoding.as_deref(), Some("embstr"));
    }

    // A header read the login may not run answers an error, not a number: weighing that error as a
    // figure, or letting it fail the whole header, shows a size the server never gave or hides the
    // ones it did. A key that expired between the scan and the read (`PTTL` -2) is such a reply too.
    #[test]
    fn a_refused_header_read_costs_only_its_own_figure() {
        let header = key_header(
            "k",
            "hash",
            &[
                Value::Int(2),
                Value::Int(-1),
                refused("no permissions to run MEMORY"),
                bulk("listpack"),
            ],
        );
        assert_eq!(header.key, "k", "the header says which key it is about");
        assert_eq!(header.kind, "hash");
        assert_eq!(header.length, Some(2));
        assert_eq!(header.ttl, Ttl::Never);
        assert_eq!(header.memory, None, "MEMORY USAGE was refused");
        assert_eq!(header.encoding.as_deref(), Some("listpack"));

        // The slots on either side of a refused TTL still answer, so a refusal is not read as the
        // count or the weight of the key.
        let other = key_header(
            "k",
            "hash",
            &[
                Value::Int(2),
                refused("no permissions to run PTTL"),
                Value::Int(9),
                refused("no permissions to run OBJECT"),
            ],
        );
        assert_eq!(other.length, Some(2), "HLEN was answered");
        assert_eq!(other.ttl, Ttl::Unknown, "PTTL was refused");
        assert_eq!(other.memory, Some(9), "MEMORY USAGE was answered");
        assert_eq!(other.encoding, None, "OBJECT ENCODING was refused");

        let gone = key_header(
            "k",
            "hash",
            &[Value::Nil, Value::Int(-2), Value::Int(9), bulk("listpack")],
        );
        assert_eq!(gone.length, None, "HLEN of a gone key answers nil");
        assert_eq!(gone.ttl, Ttl::Unknown, "-2 is a key that is not there");
    }

    // A scan reply nests its entries behind the cursor: read flat, the cursor becomes a row and the
    // pairs shift one column to the left.
    #[test]
    fn a_scan_page_shapes_its_entries_and_not_its_cursor() {
        let hash = Value::Array(vec![
            Value::BulkString(b"42".to_vec()),
            Value::Array(vec![bulk("a"), bulk("1"), bulk("b"), bulk("2")]),
        ]);
        let set = Value::Array(vec![
            Value::BulkString(b"0".to_vec()),
            Value::Array(vec![bulk("x"), bulk("y")]),
        ]);
        let shaped = shape(&args("HSCAN k 0 COUNT 1000"), &hash);
        assert_eq!(names(&shaped), ["field", "value"]);
        assert_eq!(
            rows(&shaped),
            [vec![Some("a"), Some("1")], vec![Some("b"), Some("2")]]
        );
        let shaped = shape(&args("SSCAN k 0 COUNT 1000"), &set);
        assert_eq!(names(&shaped), ["member"]);
        assert_eq!(rows(&shaped), [vec![Some("x")], vec![Some("y")]]);
        assert_eq!(scan_cursor(&hash), Some(42));
        assert_eq!(scan_cursor(&set), Some(0));
        assert_eq!(scan_cursor(&Value::Array(vec![bulk("a")])), None);
    }

    // The `index` of an LRANGE window is the element's place in the list, counted as Redis counts
    // it: numbering every page from 1 shows the same row twice over once `Load more` appended, and
    // numbering from 1 hides that the first element has place 0.
    #[test]
    fn a_list_page_numbers_from_its_own_start() {
        let reply = Value::Array(vec![bulk("x"), bulk("y")]);
        let shaped = shape(&args("LRANGE k 0 999"), &reply);
        assert_eq!(names(&shaped), ["index", "value"]);
        assert_eq!(
            rows(&shaped),
            [vec![Some("0"), Some("x")], vec![Some("1"), Some("y")]]
        );
        let shaped = shape(&args("LRANGE k 2000 2999"), &reply);
        assert_eq!(
            rows(&shaped),
            [vec![Some("2000"), Some("x")], vec![Some("2001"), Some("y")]]
        );
        // A window counted from the end has no first index to continue from.
        let shaped = shape(&args("LRANGE k -2 -1"), &reply);
        assert_eq!(
            rows(&shaped),
            [vec![Some("0"), Some("x")], vec![Some("1"), Some("y")]]
        );
    }

    // What one page shipped, in entries: a stream row is one field of an entry, so counting rows
    // would say the tab shows more of the key than it does.
    #[test]
    fn a_page_counts_entries_of_the_key_it_read() {
        let hash = Value::Array(vec![
            Value::BulkString(b"0".to_vec()),
            Value::Array(vec![bulk("a"), bulk("1"), bulk("b"), bulk("2")]),
        ]);
        let stream = Value::Array(vec![
            Value::Array(vec![
                bulk("1-0"),
                Value::Array(vec![bulk("f1"), bulk("v1"), bulk("f2"), bulk("v2")]),
            ]),
            Value::Array(vec![
                bulk("2-0"),
                Value::Array(vec![bulk("f1"), bulk("v1")]),
            ]),
        ]);
        let zset = Value::Array(vec![
            bulk("one"),
            Value::Double(1.0),
            bulk("two"),
            Value::Double(2.0),
        ]);
        let list = Value::Array(vec![bulk("v0"), bulk("v1"), bulk("v2")]);
        let set_page = Value::Array(vec![
            Value::BulkString(b"17".to_vec()),
            Value::Array(vec![bulk("m1"), bulk("m2")]),
        ]);
        assert_eq!(page_entries("hash", &hash), 2);
        assert_eq!(page_entries("stream", &stream), 2);
        assert_eq!(page_entries("zset", &zset), 2);
        assert_eq!(page_entries("list", &list), 3);
        assert_eq!(page_entries("set", &set_page), 2);
        assert_eq!(
            page_entries("set", &Value::Set(vec![bulk("m1"), bulk("m2")])),
            2
        );
        assert_eq!(page_end_id(&stream).as_deref(), Some("2-0"));
        assert_eq!(page_end_id(&Value::Array(vec![])), None);
    }

    // A scan page: the cursor Redis came back with and the entries behind it.
    fn scan_page(cursor: u64, entries: Vec<Value>) -> Value {
        Value::Array(vec![
            Value::BulkString(cursor.to_string().into_bytes()),
            Value::Array(entries),
        ])
    }

    /// A window reply of `count` members: the values of an `LRANGE`, or the pairs of a
    /// `ZRANGE … WITHSCORES`.
    fn window(count: usize, scores: bool) -> Value {
        let mut items = Vec::new();
        for n in 0..count {
            items.push(bulk(&format!("m{n}")));
            if scores {
                items.push(Value::Double(1.0));
            }
        }
        Value::Array(items)
    }

    /// An `XREVRANGE` page of `count` entries, newest first: ids `count-1` down to `0-0`.
    fn stream_page(count: usize) -> Value {
        Value::Array(
            (0..count)
                .map(|n| {
                    Value::Array(vec![
                        bulk(&format!("{}-0", count - n - 1)),
                        Value::Array(vec![bulk("f"), bulk("v")]),
                    ])
                })
                .collect(),
        )
    }

    // Where the next page starts is what `Load more` offers or withholds: a window that counts the
    // last thousand of a key twice over reads the same rows again, one that stops a thousand short
    // hides the rest, and a scan that asks for cursor 0 never ends.
    #[test]
    fn the_next_page_starts_where_this_one_left_off() {
        /// One page of a key: its kind, where the page started, the reply it came back with, what
        /// the key holds, how many entries the page carried, and where the next page must start.
        struct Case {
            kind: &'static str,
            from: KeyCursor,
            reply: Value,
            total: Option<u64>,
            entries: u64,
            wanted: Option<KeyCursor>,
        }
        let full = PAGE_ENTRIES as u64;
        let cases = [
            // a scan pages on its cursor, however many entries a round happened to carry
            Case {
                kind: "hash",
                from: KeyCursor::Start,
                reply: scan_page(17, vec![bulk("a"), bulk("1")]),
                total: Some(2_500),
                entries: 1,
                wanted: Some(KeyCursor::Scan(17)),
            },
            Case {
                kind: "set",
                from: KeyCursor::Scan(17),
                reply: scan_page(0, vec![bulk("m1")]),
                total: Some(3),
                entries: 1,
                wanted: None,
            },
            // a filtered round that matched nothing still has a cursor to carry on from: the
            // members are further along the scan, not gone
            Case {
                kind: "set",
                from: KeyCursor::Scan(17),
                reply: scan_page(23, Vec::new()),
                total: Some(5_000),
                entries: 0,
                wanted: Some(KeyCursor::Scan(23)),
            },
            // a window of exactly the count of the key is its last page
            Case {
                kind: "list",
                from: KeyCursor::Start,
                reply: window(PAGE_ENTRIES, false),
                total: Some(full),
                entries: full,
                wanted: None,
            },
            Case {
                kind: "list",
                from: KeyCursor::Start,
                reply: window(PAGE_ENTRIES, false),
                total: Some(2_500),
                entries: full,
                wanted: Some(KeyCursor::Index(full)),
            },
            // a short window that has not reached the count of the key still has no next page
            Case {
                kind: "list",
                from: KeyCursor::Index(2_000),
                reply: window(500, false),
                total: Some(2_500),
                entries: 500,
                wanted: None,
            },
            // a key the server would not count still pages while its windows come back full
            Case {
                kind: "list",
                from: KeyCursor::Start,
                reply: window(PAGE_ENTRIES, false),
                total: None,
                entries: full,
                wanted: Some(KeyCursor::Index(full)),
            },
            Case {
                kind: "zset",
                from: KeyCursor::Index(1_000),
                reply: window(PAGE_ENTRIES, true),
                total: Some(2_500),
                entries: full,
                wanted: Some(KeyCursor::Index(2_000)),
            },
            Case {
                kind: "zset",
                from: KeyCursor::Start,
                reply: window(PAGE_ENTRIES, true),
                total: Some(full),
                entries: full,
                wanted: None,
            },
            // a stream continues below its oldest entry shown, and stops at a short page
            Case {
                kind: "stream",
                from: KeyCursor::Start,
                reply: stream_page(PAGE_ENTRIES),
                total: Some(2_500),
                entries: full,
                wanted: Some(KeyCursor::Stream("0-0".to_owned())),
            },
            Case {
                kind: "stream",
                from: KeyCursor::Stream("999-0".to_owned()),
                reply: stream_page(2),
                total: Some(2_500),
                entries: 2,
                wanted: None,
            },
            // a string and a type the app does not page have no next page
            Case {
                kind: "string",
                from: KeyCursor::Start,
                reply: bulk("x"),
                total: Some(1),
                entries: 1,
                wanted: None,
            },
            Case {
                kind: "",
                from: KeyCursor::Start,
                reply: bulk("hash"),
                total: None,
                entries: 0,
                wanted: None,
            },
        ];
        for case in cases {
            let found = next_page(case.kind, &case.from, &case.reply, case.total, case.entries);
            assert_eq!(
                found, case.wanted,
                "{} from {:?} of {:?} with {} entries",
                case.kind, case.from, case.total, case.entries
            );
        }
    }

    // The worker sends these commands itself, and a user can type them back: one the read-only gate
    // refuses would fail a key that opens fine everywhere else.
    #[test]
    fn the_gate_takes_every_command_a_paged_read_sends() {
        use crate::kv::command::words;
        use crate::kv::readonly::check_read_only;
        for kind in ["string", "hash", "list", "set", "zset", "stream"] {
            for from in [
                KeyCursor::Start,
                KeyCursor::Scan(7),
                KeyCursor::Index(1_000),
                KeyCursor::Stream("3-1".to_owned()),
            ] {
                let line = view_command("k", kind, &from);
                let gate = check_read_only(&words(&parse_line(&line).unwrap()));
                assert!(gate.is_ok(), "{line}: {gate:?}");
            }
            let line = length_command("k", kind).unwrap();
            assert!(
                check_read_only(&words(&parse_line(&line).unwrap())).is_ok(),
                "{line}"
            );
        }
        for size in [0, MAX_VALUE_BYTES, MAX_VALUE_BYTES + 1] {
            let line = string_read("k", size);
            let gate = check_read_only(&words(&parse_line(&line).unwrap()));
            assert!(gate.is_ok(), "{line}: {gate:?}");
        }
    }

    // A key with a space survives view_command as one argument, quoted the way parse_line reads it back.
    #[test]
    fn view_command_quotes_a_key_that_needs_it() {
        assert_eq!(
            view_command("user:42", "hash", &KeyCursor::Start),
            "HSCAN user:42 0 COUNT 1000"
        );
        assert_eq!(
            view_command("two words", "string", &KeyCursor::Start),
            "STRLEN \"two words\""
        );
    }

    // The tree hands over escaped names: a binary key must come back as its own bytes, or clicking
    // it opens another key.
    #[test]
    fn view_command_reads_back_the_key_the_tree_showed() {
        use crate::kv::command::escape_bytes;
        for key in [&[0xff, 0xfe][..], b"a\"b\\c"] {
            let line = view_command(&escape_bytes(key), "string", &KeyCursor::Start);
            assert_eq!(
                parse_line(&line).unwrap(),
                [b"STRLEN".to_vec(), key.to_vec()]
            );
        }
    }

    /// One stream entry `[id, [field, value, …]]` as a range reply carries it.
    fn entry(id: &str, fields: &[(&str, &str)]) -> Value {
        let mut flat = Vec::new();
        for (name, value) in fields {
            flat.push(bulk(name));
            flat.push(bulk(value));
        }
        Value::Array(vec![bulk(id), Value::Array(flat)])
    }

    /// The local time the milliseconds of an entry id render as: what the time column shows them.
    fn shown(ms: i64) -> String {
        chrono::DateTime::from_timestamp(
            ms.div_euclid(1_000),
            u32::try_from(ms.rem_euclid(1_000) * 1_000_000).unwrap(),
        )
        .expect("a stamp the calendar holds")
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string()
    }

    // A stream page is a timeline of its entries, not of their fields: read field by row, an entry
    // of two fields takes two rows and the paging counts entries against rows. An entry missing one
    // of the fields the page holds has to leave that cell empty — leaving it out shifts every field
    // behind it one column to the left, so the order number reads as the type.
    #[test]
    fn a_stream_page_is_a_timeline_whose_entries_keep_their_fields_in_their_columns() {
        let page = Value::Array(vec![
            entry(
                "1700000000300-1",
                &[("type", "order.shipped"), ("order", "ORD-1003")],
            ),
            entry(
                "1700000000200-1",
                &[("order", "ORD-1002"), ("type", "order.paid")],
            ),
            entry("1700000000100-1", &[("type", "order.created")]),
        ]);
        let set = timeline(&page);
        assert_eq!(
            names(&set),
            ["time", "id", "type", "order"],
            "the fields of the page follow time and id, each named once"
        );
        assert_eq!(
            rows(&set),
            [
                vec![
                    Some(shown(1_700_000_000_300).as_str()),
                    Some("1700000000300-1"),
                    Some("order.shipped"),
                    Some("ORD-1003"),
                ],
                vec![
                    Some(shown(1_700_000_000_200).as_str()),
                    Some("1700000000200-1"),
                    Some("order.paid"),
                    Some("ORD-1002"),
                ],
                vec![
                    Some(shown(1_700_000_000_100).as_str()),
                    Some("1700000000100-1"),
                    Some("order.created"),
                    None,
                ],
            ],
            "one row per entry, its fields under their own columns"
        );

        // an id that carries no milliseconds has no time to show, and its entry is still there
        let odd = timeline(&Value::Array(vec![entry("no-such-id", &[("f", "v")])]));
        assert_eq!(rows(&odd), [vec![None, Some("no-such-id"), Some("v")]]);
    }

    // `XINFO` answers RESP2 as a flat array of `name value` pairs and RESP3 as a map, and a server
    // older than 7 says nothing about lag: read at a fixed offset, or with lag as a number that is
    // not there, a group reports another group's figures or a lag of nothing.
    #[test]
    fn the_groups_and_the_readers_of_a_stream_are_read_by_name() {
        let groups = Value::Array(vec![
            Value::Array(vec![
                bulk("name"),
                bulk("billing"),
                bulk("consumers"),
                Value::Int(2),
                bulk("pending"),
                Value::Int(1),
                bulk("last-delivered-id"),
                bulk("1700000000200-1"),
                bulk("entries-read"),
                Value::Int(2),
                bulk("lag"),
                Value::Int(1),
            ]),
            Value::Map(vec![
                (bulk("name"), bulk("shipping")),
                (bulk("consumers"), Value::Int(1)),
                (bulk("pending"), Value::Int(0)),
                (bulk("entries-read"), Value::Nil),
                (bulk("lag"), Value::Nil),
            ]),
        ]);
        assert_eq!(
            stream_groups(&groups),
            [
                StreamGroup {
                    name: "billing".to_owned(),
                    pending: 1,
                    consumers: 2,
                    lag: Some(1),
                },
                StreamGroup {
                    name: "shipping".to_owned(),
                    pending: 0,
                    consumers: 1,
                    lag: None,
                },
            ],
            "a group without lag says so, and takes no lag from the group before it"
        );

        assert_eq!(
            stream_consumers(&Value::Array(vec![Value::Array(vec![
                bulk("name"),
                bulk("worker-1"),
                bulk("pending"),
                Value::Int(1),
                bulk("idle"),
                Value::Int(92_400),
            ])])),
            [StreamConsumer {
                name: "worker-1".to_owned(),
                pending: 1,
                idle_ms: 92_400,
            }]
        );

        // the groups reply is the last of the header pipeline: read the four figure slots flat, the
        // encoding pill shows what the groups reply holds
        let header = key_header(
            "k",
            "stream",
            &[
                Value::Int(3),
                Value::Int(-1),
                Value::Int(120),
                bulk("stream"),
                groups.clone(),
            ],
        );
        assert_eq!(header.length, Some(3), "XLEN counts the entries");
        assert_eq!(header.encoding.as_deref(), Some("stream"));
        assert_eq!(header.groups.len(), 2, "the groups came with the header");
        assert_eq!(header.groups[0].pending, 1);
    }

    // Only a stream has groups to ask for, and a group name is an argument like any other: a group
    // named with a space, sent unquoted, asks for a group that does not exist.
    #[test]
    fn the_reads_of_a_stream_group_name_the_key_and_the_group_as_redis_takes_them() {
        assert_eq!(
            groups_command("shop:events", "stream").as_deref(),
            Some("XINFO GROUPS shop:events")
        );
        assert_eq!(groups_command("shop:cart:7", "list"), None);
        assert_eq!(
            consumers_command("shop:events", "billing team"),
            "XINFO CONSUMERS shop:events \"billing team\""
        );
        assert_eq!(
            parse_line(&consumers_command(&escape_bytes(b"a b"), "billing team")).unwrap(),
            [
                b"XINFO".to_vec(),
                b"CONSUMERS".to_vec(),
                b"a b".to_vec(),
                b"billing team".to_vec(),
            ],
            "a key and a group that need quoting come back as one argument each"
        );
    }

    // a folder is read to the table's limit and in batches: 450 keys read whole is the unbounded
    // read the limit exists for, and one pipeline per fifty keys is what keeps another client's
    // reply from landing between two hashes of the same folder.
    #[test]
    fn a_folder_of_four_hundred_and_fifty_keys_is_read_in_four_batches_of_fifty() {
        let keys: Vec<String> = (0..450).map(|n| format!("shop:customer:{n}")).collect();

        let batches = folder_batches(&keys);

        assert_eq!(
            batches.iter().map(|batch| batch.len()).collect::<Vec<_>>(),
            [FOLDER_BATCH; 4],
            "four pipelines of fifty keys, and the rest of the folder never read"
        );
        assert_eq!(
            batches.concat().len(),
            FOLDER_KEYS,
            "the table reads its limit of the folder"
        );
        assert_eq!(
            batches[0].first().map(String::as_str),
            Some("shop:customer:0"),
            "and reads the keys it was given, in that order"
        );

        let one = folder_batches(&keys[..FOLDER_BATCH - 1]);
        assert_eq!(one.len(), 1, "a folder smaller than a batch is one read");
    }

    // a folder of hashes is one row per key, every field in the column of its name: a key holding
    // fewer fields than the table would otherwise slide its values into the columns of the fields it
    // has not got.
    #[test]
    fn a_folder_of_hashes_lands_one_row_per_key_with_every_field_in_its_column() {
        let keys = ["shop:customer:1".to_owned(), "shop:customer:2".to_owned()];
        let replies = [
            scan_page(
                0,
                hash_entries(&[("name", "Klant 1"), ("city", "Antwerpen")]),
            ),
            scan_page(0, hash_entries(&[("city", "Gent"), ("vip", "1")])),
        ];
        let set = folder_table(&keys, &replies);
        assert_eq!(names(&set), ["key", "name", "city", "vip"]);
        assert_eq!(
            rows(&set),
            [
                vec![
                    Some("shop:customer:1"),
                    Some("Klant 1"),
                    Some("Antwerpen"),
                    None,
                ],
                vec![Some("shop:customer:2"), None, Some("Gent"), Some("1"),],
            ]
        );
    }

    // a hash with more fields than the table shows keeps its first ones and says the rest are not
    // there: without the mark a customer with a hidden phone number reads as one without it, and a
    // scan that stopped at its count hides fields the same way. A hash of exactly as many fields as
    // the table shows hides nothing and gets no mark.
    #[test]
    fn a_hash_with_more_fields_than_the_table_holds_shows_the_first_hundred_and_a_mark() {
        let wide: Vec<(String, String)> = (0..FOLDER_FIELDS + 30)
            .map(|n| (format!("f{n}"), format!("v{n}")))
            .collect();
        let pairs: Vec<(&str, &str)> = wide.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        let keys = [
            "shop:wide".to_owned(),
            "shop:plain".to_owned(),
            "shop:exact".to_owned(),
        ];
        let replies = [
            scan_page(0, hash_entries(&pairs)),
            scan_page(17, hash_entries(&[("name", "Klant 1")])),
            scan_page(0, hash_entries(&pairs[..FOLDER_FIELDS])),
        ];
        let set = folder_table(&keys, &replies);
        assert_eq!(
            set.columns().len(),
            FOLDER_FIELDS + 3,
            "the key, the fields of both hashes, and the mark"
        );
        assert_eq!(set.columns().last().unwrap().name, FOLDER_CUT);
        assert_eq!(set.cell(0, 1), Some("v0"), "the first fields are shown");
        assert_eq!(set.cell(0, FOLDER_FIELDS + 2), Some(FOLDER_CUT));
        assert_eq!(
            set.cell(1, FOLDER_FIELDS + 2),
            Some(FOLDER_CUT),
            "its scan says more fields follow"
        );
        assert_eq!(
            set.cell(1, FOLDER_FIELDS + 1),
            Some("Klant 1"),
            "and what it did show stays in its own column"
        );
        assert_eq!(
            set.cell(2, FOLDER_FIELDS + 2),
            None,
            "a hash of exactly the fields the table shows hides nothing"
        );
    }

    // a folder table keeps a key that answered nothing: the row is the key, and dropping it would
    // hide that the folder holds it.
    #[test]
    fn a_folder_table_keeps_a_key_that_answered_nothing() {
        let keys = ["shop:gone".to_owned()];
        let set = folder_table(&keys, &[refused("no such key")]);
        assert_eq!(names(&set), ["key"]);
        assert_eq!(rows(&set), [vec![Some("shop:gone")]]);
    }

    // one folder read is one page of one hash: unbounded, a folder of big hashes reads the whole
    // keyspace through one menu entry.
    #[test]
    fn a_folder_read_asks_one_hash_for_its_first_page_of_fields() {
        assert_eq!(
            folder_read_command("shop:customer:1"),
            "HSCAN shop:customer:1 0 COUNT 100"
        );
        assert_eq!(
            parse_line(&folder_read_command(&escape_bytes(b"shop:carts 7"))).unwrap(),
            [
                b"HSCAN".to_vec(),
                b"shop:carts 7".to_vec(),
                b"0".to_vec(),
                b"COUNT".to_vec(),
                b"100".to_vec()
            ],
            "a key that needs quoting is one argument"
        );
    }

    /// The entries of an `HSCAN` page: its field/value pairs, flat as Redis sends them.
    fn hash_entries(fields: &[(&str, &str)]) -> Vec<Value> {
        fields
            .iter()
            .flat_map(|(name, value)| [bulk(name), bulk(value)])
            .collect()
    }
}
