//! The messages of one topic: what the Messages tab asks a broker for, how a walk over them steps,
//! and what one message of its answers is. Every request built here is a GET on a path the
//! read-only list names, with no query parameter that makes the broker act.
//!
//! A broker hands out one message per request, so a read of N messages is a walk of N requests:
//! `examinemessage` counted from the start or the end of the topic, and `ledger/{ledger}/entry/{entry}`
//! counted forward from the message a `messageid/{time}` answer names. The subscription peek is
//! never asked: it can create a subscription.

use serde_json::Value;

use crate::pulsar::protocol::{Method, PulsarRequest};

/// The most messages one read of the page asks for.
pub const MAX_MESSAGES: u32 = 1_000;

/// The number of messages the page asks for when the user left the count alone.
pub const DEFAULT_MESSAGES: u32 = 50;

/// The most parts of a topic one read walks: a topic split over more is read by its first parts,
/// because every part costs a request per message.
pub const MAX_PARTITIONS: u64 = 64;

/// Bytes of one payload the walk keeps; the page names the rest without showing it. This is the
/// size the value view parses, so the pane shows exactly what the walk brought.
pub const MAX_PAYLOAD_BYTES: usize = 1 << 20;

/// Where a read of a topic's messages starts, and how many it asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The newest `count` messages, listed newest first.
    Latest(u32),
    /// The oldest `count` messages, listed oldest first.
    Earliest(u32),
    /// The `count` messages published at or after `at` — milliseconds since the epoch — listed
    /// oldest first.
    From { at: i64, count: u32 },
}

impl Ask {
    /// How many messages the read asks for: at least one, at most [`MAX_MESSAGES`].
    pub fn count(self) -> u32 {
        match self {
            Ask::Latest(count) | Ask::Earliest(count) | Ask::From { count, .. } => {
                count.clamp(1, MAX_MESSAGES)
            }
        }
    }

    /// Whether the page lists what this read brings newest first.
    pub fn newest_first(self) -> bool {
        matches!(self, Ask::Latest(_))
    }
}

impl Default for Ask {
    fn default() -> Self {
        Ask::Latest(DEFAULT_MESSAGES)
    }
}

/// Where the broker keeps one message: its ledger and the entry in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    /// The ledger the message is written to.
    pub ledger: i64,
    /// The entry of the message in that ledger.
    pub entry: i64,
}

impl Position {
    /// Whether this position stands at or after `end`, the topic's last message.
    pub fn at_or_after(self, end: Self) -> bool {
        self.ledger > end.ledger || (self.ledger == end.ledger && self.entry >= end.entry)
    }
}

/// One message of a topic as the page lists it and shows its payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Where the broker keeps it, as its own answer names it: `247:4`.
    pub id: String,
    /// Milliseconds since the epoch the producer published it; 0 when the broker named none.
    pub published_at: i64,
    /// The key the producer gave it; empty when it carries none.
    pub key: String,
    /// Bytes the payload holds, whether or not the walk kept all of them.
    pub size: u64,
    /// The payload, at most [`MAX_PAYLOAD_BYTES`] of it.
    pub payload: Vec<u8>,
    /// The `X-Pulsar-*` headers the broker answered with, by name.
    pub properties: Vec<(String, String)>,
}

/// The topics a walk of `topic` reads: the topic itself when the broker keeps it whole, and one per
/// part when it is split — a partitioned topic holds no messages of its own.
pub fn readable(topic: &str, partitions: u64) -> Vec<String> {
    if partitions == 0 {
        return vec![topic.to_owned()];
    }
    (0..partitions.min(MAX_PARTITIONS))
        .map(|part| format!("{topic}-partition-{part}"))
        .collect()
}

/// The request that says how many parts `topic` is split over; a whole topic answers none.
pub fn partitions_request(topic: &str) -> PulsarRequest {
    get(format!("/admin/v2/persistent/{topic}/partitions"))
}

/// The `k`-th message counting back from the end of `topic`, `k` from 1: the broker answers the
/// last message for 1, the one before it for 2, and refuses a `k` before the topic's first message.
pub fn latest_request(topic: &str, k: u32) -> PulsarRequest {
    get(format!(
        "/admin/v2/persistent/{topic}/examinemessage?initialPosition=latest&messagePosition={k}"
    ))
}

/// The `k`-th message counting forward from the start of `topic`, `k` from 1: the broker answers
/// the first message for 1 and keeps answering its last one once the topic holds fewer.
pub fn earliest_request(topic: &str, k: u32) -> PulsarRequest {
    get(format!(
        "/admin/v2/persistent/{topic}/examinemessage?initialPosition=earliest&messagePosition={k}"
    ))
}

/// The one message of `topic` at `at`.
pub fn entry_request(topic: &str, at: Position) -> PulsarRequest {
    get(format!(
        "/admin/v2/persistent/{topic}/ledger/{}/entry/{}",
        at.ledger, at.entry
    ))
}

/// The id of the first message of `topic` published at or after `at_ms`: where a read from a time
/// starts walking.
pub fn start_request(topic: &str, at_ms: i64) -> PulsarRequest {
    get(format!("/admin/v2/persistent/{topic}/messageid/{at_ms}"))
}

/// The id of the last message of `topic`: where a walk forward stops.
pub fn end_request(topic: &str) -> PulsarRequest {
    get(format!("/admin/v2/persistent/{topic}/lastMessageId"))
}

/// The ledger and entry a `messageid` or `lastMessageId` answer names; None when it names neither.
pub fn answer_position(body: &Value) -> Option<Position> {
    Some(Position {
        ledger: body["ledgerId"].as_i64()?,
        entry: body["entryId"].as_i64()?,
    })
}

/// The ledger and entry an `X-Pulsar-Message-ID` header names: `247:4`, and `247:4:-1:-1` when the
/// broker words the message's batch position too.
pub fn header_position(value: &str) -> Option<Position> {
    let (ledger, rest) = value.trim().split_once(':')?;
    Some(Position {
        ledger: ledger.parse().ok()?,
        entry: rest.split(':').next()?.parse().ok()?,
    })
}

/// The milliseconds since the epoch an `X-Pulsar-publish-time` header names:
/// `2026-11-17T07:24:58.105Z`; None for any other word.
pub fn publish_ms(value: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(value.trim())
        .ok()
        .map(|at| at.timestamp_millis())
}

/// One message out of the `X-Pulsar-*` headers and the body of a broker answer.
pub fn message(headers: &[(String, String)], body: &[u8]) -> Message {
    let header = |name: &str| {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    let mut properties = headers.to_vec();
    properties.sort_by(|(name, _), (other, _)| name.cmp(other));
    Message {
        id: header("x-pulsar-message-id").unwrap_or_default().to_owned(),
        published_at: header("x-pulsar-publish-time")
            .and_then(publish_ms)
            .unwrap_or_default(),
        key: header("x-pulsar-partition-key")
            .unwrap_or_default()
            .to_owned(),
        size: body.len() as u64,
        payload: body[..body.len().min(MAX_PAYLOAD_BYTES)].to_vec(),
        properties,
    }
}

/// Whether a broker's refusal says the walk asked for a position the topic does not hold: the end
/// of the walk, not a failure the user reads. `examinemessage` answers a position before the topic's
/// first message with BookKeeper's "not enough" code, and a topic that holds no messages at all —
/// one part of a partitioned topic among them — refuses the look outright.
pub fn past_the_end(status: u16, body: &str) -> bool {
    (status == 500 && body.contains("Incorrect parameter input"))
        || (status == 412 && body.contains("total message is zero"))
}

/// Puts `message` into `kept`, which holds what one read brought in the order its [`Ask`] lists it,
/// and drops what falls off the end of that read.
pub fn file(kept: &mut Vec<Message>, message: Message, ask: Ask) {
    let at = if ask.newest_first() {
        kept.partition_point(|held| held.published_at >= message.published_at)
    } else {
        kept.partition_point(|held| held.published_at <= message.published_at)
    };
    kept.insert(at, message);
    kept.truncate(ask.count() as usize);
}

/// Whether the payload of `message` holds `grep`, ignoring case; an empty grep holds every message.
pub fn matches(message: &Message, grep: &str) -> bool {
    if grep.is_empty() {
        return true;
    }
    holds(String::from_utf8_lossy(&message.payload).as_ref(), grep)
}

/// Which rows of a message list a grep leaves, kept between the frames that draw it: a window of a
/// thousand messages, each up to a megabyte, is searched once — when the grep or the list changes —
/// and not again on every frame the list is drawn or scrolled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// The grep these rows were made with.
    grep: String,
    /// How many messages the list held when they were made.
    read: usize,
    /// The id of its last message then: a message filed into a window that is already full replaces
    /// the one that falls off its end, so the number of messages alone does not say the list moved.
    last: String,
    /// The rows that held the grep, in the order of the list.
    rows: Vec<usize>,
}

impl Filter {
    /// The rows of `messages` whose payload holds `grep`, kept from the last call while neither the
    /// grep nor the list changed. A list changes when it holds another number of messages or when
    /// its last message is another one: [`file`] puts a message in the middle of a full window and
    /// drops the end of it, which is what the parts of a partitioned topic do to one window.
    pub fn rows(&mut self, messages: &[Message], grep: &str) -> &[usize] {
        let last = messages.last().map_or("", |held| held.id.as_str());
        if self.grep != grep || self.read != messages.len() || self.last != last {
            self.grep = grep.to_owned();
            self.read = messages.len();
            self.last = last.to_owned();
            self.rows = (0..messages.len())
                .filter(|index| matches(&messages[*index], grep))
                .collect();
        }
        &self.rows
    }
}

/// Whether `text` holds `needle` anywhere, ignoring case, without copying either of them.
fn holds(text: &str, needle: &str) -> bool {
    let first = match needle.chars().next() {
        Some(first) => first,
        None => return true,
    };
    let mut rest = text;
    while let Some(at) = rest.find(|one: char| same_ignore_case(one, first)) {
        let candidate = &rest[at..];
        if begins(candidate, needle) {
            return true;
        }
        rest = &candidate[first.len_utf8()..];
    }
    false
}

/// Whether `text` starts with `needle`, ignoring case.
fn begins(text: &str, needle: &str) -> bool {
    let mut text = text.chars();
    needle
        .chars()
        .all(|needle| text.next().is_some_and(|one| same_ignore_case(one, needle)))
}

/// Whether two characters are the same letter, whatever their case.
fn same_ignore_case(one: char, other: char) -> bool {
    one == other || one.to_lowercase().eq(other.to_lowercase())
}

/// One GET on `path`: a walk reads nothing else of a broker.
fn get(path: String) -> PulsarRequest {
    PulsarRequest {
        method: Method::Get,
        path,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::pulsar::readonly::check;

    /// A message of `at` milliseconds published, of `size` bytes, with `payload`.
    fn message_at(at: i64, payload: &str) -> Message {
        Message {
            id: format!("247:{at}"),
            published_at: at,
            key: String::new(),
            size: payload.len() as u64,
            payload: payload.as_bytes().to_vec(),
            properties: Vec::new(),
        }
    }

    // A walk that asks the broker for something else than one message — the subscription peek, a
    // partitioned topic's own name, a query parameter the broker acts on — is a hole in the browser,
    // and a walk that asks twice for one message never reaches the last one.
    #[test]
    fn a_walk_asks_one_request_per_message_on_paths_the_list_names() {
        let requests = [
            partitions_request("public/default/orders"),
            latest_request("public/default/orders", 1),
            latest_request("public/default/orders", 3),
            earliest_request("public/default/orders", 2),
            start_request("public/default/orders", 1_700_000_000_000),
            end_request("public/default/orders"),
            entry_request(
                "public/default/orders",
                Position {
                    ledger: 247,
                    entry: 4,
                },
            ),
        ];
        let paths: Vec<String> = requests.iter().map(|req| req.path.clone()).collect();
        assert_eq!(
            paths,
            [
                "/admin/v2/persistent/public/default/orders/partitions",
                "/admin/v2/persistent/public/default/orders/examinemessage?initialPosition=latest&messagePosition=1",
                "/admin/v2/persistent/public/default/orders/examinemessage?initialPosition=latest&messagePosition=3",
                "/admin/v2/persistent/public/default/orders/examinemessage?initialPosition=earliest&messagePosition=2",
                "/admin/v2/persistent/public/default/orders/messageid/1700000000000",
                "/admin/v2/persistent/public/default/orders/lastMessageId",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/4",
            ]
        );
        for req in &requests {
            assert_eq!(check(req), Ok(()), "{}", req.path);
        }
    }

    // A count of nothing asks the broker for nothing and a count over the page's ceiling walks a
    // topic for minutes: both are held to what the page shows.
    #[test]
    fn a_read_asks_for_at_least_one_and_at_most_a_thousand() {
        assert_eq!(Ask::default(), Ask::Latest(DEFAULT_MESSAGES));
        assert_eq!(Ask::Latest(0).count(), 1);
        assert_eq!(Ask::Latest(50).count(), 50);
        assert_eq!(Ask::Earliest(9_999).count(), MAX_MESSAGES);
        assert_eq!(Ask::From { at: 1, count: 0 }.count(), 1);
        assert!(Ask::Latest(3).newest_first());
        assert!(!Ask::Earliest(3).newest_first());
        assert!(!Ask::From { at: 0, count: 3 }.newest_first());
    }

    // The row of a message is its publish time, its key and its id, all three out of the headers:
    // a publish time read as nothing sorts every message to one moment, and a key left out is a
    // message the user cannot tell apart from its neighbour.
    #[test]
    fn a_message_reads_its_own_headers() {
        let headers = [
            ("x-pulsar-message-id".to_owned(), "247:4:-1:-1".to_owned()),
            (
                "x-pulsar-publish-time".to_owned(),
                "2026-11-17T07:24:58.105Z".to_owned(),
            ),
            (
                "x-pulsar-partition-key".to_owned(),
                "agreement-42".to_owned(),
            ),
            (
                "x-pulsar-producer-name".to_owned(),
                "standalone-0-8".to_owned(),
            ),
        ];
        let held = message(&headers, b"{\"a\":1}");
        assert_eq!(held.id, "247:4:-1:-1");
        assert_eq!(held.key, "agreement-42");
        assert_eq!(held.size, 7);
        assert_eq!(held.payload, b"{\"a\":1}".to_vec());
        assert_eq!(
            held.published_at,
            publish_ms("2026-11-17T07:24:58.105Z").expect("a moment")
        );
        assert_eq!(
            held.properties,
            [
                ("x-pulsar-message-id".to_owned(), "247:4:-1:-1".to_owned()),
                (
                    "x-pulsar-partition-key".to_owned(),
                    "agreement-42".to_owned()
                ),
                (
                    "x-pulsar-producer-name".to_owned(),
                    "standalone-0-8".to_owned()
                ),
                (
                    "x-pulsar-publish-time".to_owned(),
                    "2026-11-17T07:24:58.105Z".to_owned()
                ),
            ]
        );

        assert_eq!(publish_ms("yesterday"), None);
        assert_eq!(
            header_position("247:4"),
            Some(Position {
                ledger: 247,
                entry: 4
            })
        );
        assert_eq!(header_position("no id"), None);
        assert_eq!(
            answer_position(&json!({"ledgerId": 247, "entryId": 5})),
            Some(Position {
                ledger: 247,
                entry: 5
            })
        );
        assert_eq!(answer_position(&json!(null)), None);
    }

    // A payload the broker holds is not the page's memory: over a mebibyte the walk keeps its first
    // mebibyte and still says how large the payload is, so the pane can name what it left out.
    #[test]
    fn a_payload_over_a_mebibyte_is_cut_to_its_first_mebibyte() {
        let body = vec![b'x'; MAX_PAYLOAD_BYTES + 4_096];
        let held = message(&[], &body);
        assert_eq!(held.payload.len(), MAX_PAYLOAD_BYTES);
        assert_eq!(held.size, (MAX_PAYLOAD_BYTES + 4_096) as u64);
    }

    // A walk ends where the topic ends: the answer BookKeeper gives for a position before the
    // topic's first message is the end of the walk, and so is the refusal of a topic holding no
    // messages — while a topic that is not there at all is a failure the user has to read.
    #[test]
    fn walking_past_the_topic_is_the_end_and_not_a_failure() {
        assert!(past_the_end(
            500,
            r#"{"reason":"--- An unexpected error occurred --- Message: Incorrect parameter input error code: -14"}"#
        ));
        assert!(past_the_end(
            412,
            r#"{"reason":"Could not examine messages due to the total message is zero"}"#
        ));
        assert!(!past_the_end(
            404,
            r#"{"reason":"Topic persistent://public/default/orders not found"}"#
        ));
        assert!(!past_the_end(500, r#"{"reason":"Internal server error"}"#));
    }

    // The list is the read's window: a newest-first read that appends what it walked shows the
    // oldest message first, and a walk over the window's end has to drop the message that falls off
    // it rather than grow past what was asked for.
    #[test]
    fn messages_are_filed_in_the_order_the_read_lists_them_and_no_further() {
        let mut newest = Vec::new();
        for at in [5, 4, 3, 2] {
            file(&mut newest, message_at(at, "m"), Ask::Latest(3));
        }
        assert_eq!(
            newest
                .iter()
                .map(|held| held.published_at)
                .collect::<Vec<_>>(),
            [5, 4, 3]
        );

        let mut oldest = Vec::new();
        for at in [1, 2, 3, 4] {
            file(
                &mut oldest,
                message_at(at, "m"),
                Ask::From { at: 1, count: 2 },
            );
        }
        assert_eq!(
            oldest
                .iter()
                .map(|held| held.published_at)
                .collect::<Vec<_>>(),
            [1, 2]
        );
    }

    // Messages published in the same millisecond — one batch, one publish time — still keep the
    // order the read walked them in: a tie that sorts by insertion puts the newest of a batch first
    // in a newest-first window, and one that drops the last of them cuts a message off the window.
    #[test]
    fn messages_of_one_millisecond_keep_the_order_the_walk_brought_them() {
        let mut newest = Vec::new();
        for entry in [3, 2, 1] {
            let mut held = message_at(7, "m");
            held.id = format!("247:{entry}");
            file(&mut newest, held, Ask::Latest(3));
        }
        assert_eq!(
            newest
                .iter()
                .map(|held| held.id.as_str())
                .collect::<Vec<_>>(),
            ["247:3", "247:2", "247:1"],
            "newest first, and the walk's own order inside the millisecond"
        );

        // The parts of a split topic are walked one after another and share the window: a merge that
        // keeps one part's messages drops the other part's newest.
        let mut parts = Vec::new();
        for (ledger, entry) in [(247, 0), (247, 1), (248, 0), (248, 1)] {
            let mut held = message_at(10 + entry, "m");
            held.id = format!("{ledger}:{entry}");
            file(&mut parts, held, Ask::Latest(3));
        }
        assert_eq!(
            parts
                .iter()
                .map(|held| held.id.as_str())
                .collect::<Vec<_>>(),
            ["247:1", "248:1", "247:0"],
            "both parts in one window, newest first, ties in the order the walk brought them, cut at what was asked for"
        );
    }

    // Grep is what finds the one message of an agreement in a window of five hundred: it looks in
    // the payload, ignores case, and an empty grep is no filter at all.
    #[test]
    fn grep_keeps_the_messages_whose_payload_holds_it() {
        let held = message_at(1, "{\"agreement\":\"AGREEMENT-42\"}");
        assert!(matches(&held, "agreement-42"));
        assert!(matches(&held, "Agreement-42"));
        assert!(!matches(&held, "agreement-43"));
        assert!(matches(&held, ""));

        let binary = Message {
            payload: vec![0, 1, 2, 3],
            ..message_at(1, "")
        };
        assert!(!matches(&binary, "agreement"));
    }

    // A partitioned topic holds its messages on its parts: a walk of its own name reads a topic the
    // broker answers with "not found", and a walk of every part of a topic split over thousands of
    // them costs a request per message per part.
    #[test]
    fn a_partitioned_topic_is_walked_part_by_part() {
        assert_eq!(
            readable("public/default/orders", 0),
            ["public/default/orders"]
        );
        assert_eq!(
            readable("public/default/orders", 2),
            [
                "public/default/orders-partition-0",
                "public/default/orders-partition-1"
            ]
        );
        assert_eq!(
            readable("public/default/orders", 10_000).len(),
            MAX_PARTITIONS as usize
        );
    }
}
