//! The Pulsar thread: reaching the broker, minting the service-account token and minting it again
//! before it expires, refusing every request the read-only list does not name before a byte of it
//! goes out, and shaping every answer into result sets.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use ureq::Agent;
use ureq::http::{self, Response};
use ureq::tls::TlsConfig;

use crate::conn::config::{ConnConfig, DbKey};
use crate::engine::event::Event;
use crate::engine::http::{encode_non_ascii, excerpt};
use crate::engine::{Handle, Uplink};
use crate::pulsar::console::parse_console;
use crate::pulsar::messages::{self, Ask, Message, Position};
use crate::pulsar::protocol::{Method, PulsarCommand, PulsarConfig, PulsarRequest};
use crate::pulsar::readonly::check;
use crate::pulsar::reply::shape;
use crate::pulsar::schema::{self, TopicSchema};
use crate::pulsar::token::{self, Token};
use crate::pulsar::tree::{self, TopicAnswer, TopicNode, TopicStats};

/// How long one request may take, connect to last byte, before it fails.
const TIMEOUT: Duration = Duration::from_secs(30);
/// The largest response body read; a bigger one would take the UI's memory.
const BODY_LIMIT: u64 = 64 * 1024 * 1024;
/// What the UI is told about a response over [`BODY_LIMIT`].
const TOO_LARGE: &str = "response larger than 64 MiB; narrow the request";
/// What the UI is told about a query it cancelled itself.
const CANCELLED: &str = "cancelled";
/// What the UI is told about a command with no broker to run on.
const NOT_CONNECTED: &str = "not connected";
/// The request a connect runs: the broker's version, the banner the connection bar shows.
const VERSION: &str = "/admin/v2/brokers/version";

/// The channels to the engine thread; see [`Handle`].
pub type PulsarHandle = Handle<PulsarCommand>;

/// Starts the Pulsar thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> PulsarHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let handle_cancel = Arc::clone(&cancel);
    std::thread::spawn(move || run(cmd_rx, evt_tx, cancel, notify));
    Handle {
        commands,
        events,
        cancel: handle_cancel,
    }
}

/// Owns the broker settings until the UI goes away, handling one command at a time.
fn run(
    cmd_rx: Receiver<PulsarCommand>,
    evt_tx: Sender<Event>,
    cancel: Arc<AtomicBool>,
    notify: impl Fn() + Send + 'static,
) {
    let mut broker = None;
    while let Ok(cmd) = cmd_rx.recv() {
        let uplink = Uplink {
            events: &evt_tx,
            notify: &notify,
            cancel: &cancel,
        };
        if !handle(cmd, &mut broker, uplink) {
            break;
        }
    }
}

/// A broker that answered: the HTTP agent with its pooled connections, the settings it was reached
/// with, and the token minted for it. Its credentials never leave this struct and are never formatted.
struct Broker {
    agent: Agent,
    config: PulsarConfig,
    token: Option<Token>,
    timeout: Duration,
}

impl Broker {
    /// A broker reached with these settings, each request given `timeout`.
    fn new(config: PulsarConfig, timeout: Duration) -> Self {
        Self {
            agent: agent(&config, timeout),
            config,
            token: None,
            timeout,
        }
    }
}

/// One HTTP answer: its status, the `X-Pulsar-*` headers it came with, and its body as read,
/// within [`BODY_LIMIT`]. The body is kept as bytes because a message payload is not required to be
/// text; the JSON answers are read out of the same bytes.
struct Answer {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Answer {
    /// Whether the broker answered with a 2xx.
    fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Its body as the text a JSON answer is.
    fn text(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.body)
    }
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
fn handle(cmd: PulsarCommand, broker: &mut Option<Broker>, uplink: Uplink<'_>) -> bool {
    match cmd {
        // A connect replaces the broker it follows, so a failed one leaves nothing behind that the
        // UI, which was told it failed, could still run a command on.
        PulsarCommand::Connect(config) => {
            *broker = None;
            let mut open = Broker::new(config, TIMEOUT);
            let server = match server_version(&mut open) {
                Ok(server) => server,
                Err(message) => return uplink.send(Event::ConnectFailed { message }),
            };
            if !uplink.send(Event::Connected { server }) {
                return false;
            }
            let key = DbKey {
                server_name: open.config.base_url.clone(),
                database: open.config.scope(),
            };
            *broker = Some(open);
            uplink.send(Event::ContextChanged(key))
        }
        PulsarCommand::Execute { query_id, script } => {
            // A flag set for a query that already ended, or for none at all, may not eat this one.
            uplink.cancel.store(false, Ordering::Relaxed);
            match broker.as_mut() {
                None => uplink.send(Event::QueryFailed {
                    query_id,
                    message: NOT_CONNECTED.to_owned(),
                }),
                Some(open) => execute(open, query_id, &script, uplink),
            }
        }
        PulsarCommand::List { request_id, node } => {
            let answer = match broker.as_mut() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => list(open, &node),
            };
            uplink.send(match answer {
                Ok(answer) => Event::PulsarListed {
                    request_id,
                    node,
                    answer,
                },
                Err(message) => Event::PulsarListFailed {
                    request_id,
                    node,
                    message,
                },
            })
        }
        PulsarCommand::Stats {
            query_id,
            topic,
            partitioned,
        } => {
            // A flag set for a query that already ended, or for none at all, may not eat this one.
            uplink.cancel.store(false, Ordering::Relaxed);
            let started = Instant::now();
            let answer = match broker.as_mut() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => stats(open, &topic, partitioned),
            };
            match answer {
                Ok(stats) => {
                    uplink.send(Event::PulsarStats { query_id, stats })
                        && uplink.send(Event::QueryDone {
                            query_id,
                            elapsed: started.elapsed(),
                            total_rows: 0,
                        })
                }
                Err(message) => uplink.send(Event::QueryFailed { query_id, message }),
            }
        }
        PulsarCommand::Messages {
            query_id,
            topic,
            partitioned,
            ask,
        } => {
            // A flag set for a query that already ended, or for none at all, may not eat this one.
            uplink.cancel.store(false, Ordering::Relaxed);
            let started = Instant::now();
            let read = match broker.as_mut() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => read_messages(open, &topic, partitioned, ask, query_id, &uplink),
            };
            match read {
                Ok(messages) => uplink.send(Event::QueryDone {
                    query_id,
                    elapsed: started.elapsed(),
                    total_rows: messages,
                }),
                Err(message) => uplink.send(Event::QueryFailed { query_id, message }),
            }
        }
        PulsarCommand::Schema { topic } => {
            let answer = match broker.as_mut() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => read_schema(open, &topic),
            };
            uplink.send(match answer {
                Ok(schema) => Event::PulsarSchema { topic, schema },
                Err(message) => Event::PulsarSchemaFailed { topic, message },
            })
        }
        PulsarCommand::Disconnect => {
            *broker = None;
            uplink.send(Event::Disconnected)
        }
        PulsarCommand::Shutdown => false,
    }
}

/// The HTTP agent for these settings: one budget per request, statuses read as answers, the
/// certificate check off when the profile trusts any certificate, and no redirect followed — a 3xx
/// to a path the gate never judged would otherwise be fetched and answered as if it were asked for.
fn agent(config: &PulsarConfig, timeout: Duration) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(
            TlsConfig::builder()
                .disable_verification(config.insecure)
                .build(),
        )
        .build()
        .new_agent()
}

/// Asks the broker these settings reach for its version once and returns the banner it gives; it
/// runs nothing else.
pub(crate) fn test_connect(cfg: &ConnConfig) -> Result<String, String> {
    test_connect_within(PulsarConfig::from_conn(cfg), TIMEOUT)
}

/// [`test_connect`] with each request given `timeout`.
fn test_connect_within(config: PulsarConfig, timeout: Duration) -> Result<String, String> {
    let mut open = Broker::new(config, timeout);
    server_version(&mut open)
}

/// `Pulsar <version>` from `GET /admin/v2/brokers/version`, the request that tells a broker that
/// answers from a host that does not answer, or refuses the token.
fn server_version(open: &mut Broker) -> Result<String, String> {
    let answer = request(
        open,
        &PulsarRequest {
            method: Method::Get,
            path: VERSION.to_owned(),
        },
    )?;
    let version = version_text(&success_json(&answer)?);
    Ok(if version.is_empty() {
        "Pulsar".to_owned()
    } else {
        format!("Pulsar {version}")
    })
}

/// The version the broker named, without the quotes a JSON string carries; empty when the answer
/// names none.
fn version_text(body: &Value) -> String {
    match body {
        Value::Null => String::new(),
        Value::String(text) => text.trim().trim_matches('"').to_owned(),
        other => other.to_string(),
    }
}

/// Runs every request of one script, each answer shaped into its result sets, and reports how the
/// query ended; false means the UI dropped its receiver. A script the parser refuses, a request the
/// gate refuses, or a request that fails ends the query: what came before it stands and what comes
/// after it never goes out.
fn execute(open: &mut Broker, query_id: u64, script: &str, uplink: Uplink<'_>) -> bool {
    let started = Instant::now();
    let mut set_index = 0;
    let mut total_rows = 0;

    let outcome = (|| -> Result<bool, String> {
        for req in parse_console(script)? {
            if uplink.cancel.load(Ordering::Relaxed) {
                return Err(CANCELLED.to_owned());
            }
            let answer = request(open, &req)?;
            for set in shape(&success_json(&answer)?) {
                total_rows += set.row_count() as u64;
                if !uplink.send(Event::ResultStarted {
                    query_id,
                    set_index,
                    columns: set.columns().to_vec(),
                }) || !uplink.send(Event::Rows {
                    query_id,
                    set_index,
                    rows: set,
                }) {
                    return Ok(false);
                }
                set_index += 1;
            }
        }
        Ok(true)
    })();

    match outcome {
        Ok(false) => false,
        Ok(true) => uplink.send(Event::QueryDone {
            query_id,
            elapsed: started.elapsed(),
            total_rows,
        }),
        Err(message) => uplink.send(Event::QueryFailed { query_id, message }),
    }
}

/// Reads one node of the topic tree: its requests, each judged by the gate like every other request,
/// and what the broker answers shaped into what the tree shows. A topic asks its partition count
/// first, because a partitioned topic keeps its stats on its partitions and answers its bare name
/// with "Topic not found".
fn list(open: &mut Broker, node: &TopicNode) -> Result<TopicAnswer, String> {
    let mut bodies = Vec::new();
    for req in node.requests() {
        bodies.push(body(open, &req)?);
    }
    Ok(match node {
        TopicNode::Topic { topic } => {
            let metadata = &bodies[0];
            let partitions = metadata["partitions"].as_u64().unwrap_or_default();
            let mut stats = Vec::new();
            for req in TopicNode::stats_requests(topic, partitions) {
                stats.push(body(open, &req)?);
            }
            TopicAnswer::Topic(tree::detail(metadata, &stats))
        }
        node => TopicAnswer::Children(tree::children(node, &bodies)),
    })
}

/// One request's body as JSON, the gate judging it before a byte goes out.
fn body(open: &mut Broker, req: &PulsarRequest) -> Result<Value, String> {
    success_json(&request(open, req)?)
}

/// Reads the figures of one topic's page: the one stats request whose answer the broker already
/// sums, judged by the gate like every other request.
fn stats(open: &mut Broker, topic: &str, partitioned: bool) -> Result<TopicStats, String> {
    let body = body(open, &tree::page_request(topic, partitioned))?;
    Ok(tree::topic_stats(topic, &body, now_ms()))
}

/// Reads the schema of one topic: the one GET the admin API answers with its definition. A broker
/// that holds none for the topic refuses it with "Schema not found", which is a topic shown without
/// a schema and not a read the user has to be told failed.
fn read_schema(open: &mut Broker, topic: &str) -> Result<Option<TopicSchema>, String> {
    let answer = request(open, &schema::request(topic))?;
    if answer.status == 404 {
        return Ok(None);
    }
    Ok(schema::answer(topic, &success_json(&answer)?))
}

/// Milliseconds since the unix epoch: the clock the page says its figures are of.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

/// Sends one request to the broker: the gate judges it first, refusing every method that is not a
/// GET before a socket is opened, and [`send_once`] builds nothing but a GET. A broker that refuses
/// the token once gets one freshly minted attempt, then the refusal.
fn request(open: &mut Broker, req: &PulsarRequest) -> Result<Answer, String> {
    check(req).map_err(|refused| refused.to_string())?;
    let url = format!("{}{}", open.config.base_url, encode_non_ascii(&req.path));
    let answer = send_once(open, &url)?;
    if answer.status != 401 || !open.config.service_account() {
        return Ok(answer);
    }
    open.token = None;
    let again = send_once(open, &url)?;
    if again.status == 401 {
        return Err(format!(
            "401: the broker refused this service account: {}",
            excerpt(&again.text())
        ));
    }
    Ok(again)
}

/// One GET on the broker: the token minted when the profile has a service account and none is in
/// hand, the body read within [`BODY_LIMIT`], the `X-Pulsar-*` headers a message is read from, and
/// any transport failure worded for the user.
fn send_once(open: &mut Broker, url: &str) -> Result<Answer, String> {
    let mut builder = http::Request::builder().method(http::Method::GET).uri(url);
    if open.config.service_account() {
        builder = builder.header("Authorization", authorize(open)?);
    }
    let request = builder.body(()).map_err(|error| error.to_string())?;
    let mut response: Response<ureq::Body> =
        open.agent.run(request).map_err(|error| match error {
            ureq::Error::Timeout(_) => format!(
                "no answer from {} within {} s",
                open.config.base_url,
                open.timeout.as_secs()
            ),
            other => format!("cannot reach {}: {other}", open.config.base_url),
        })?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter(|(name, _)| name.as_str().starts_with("x-pulsar-"))
        .map(|(name, value)| {
            (
                name.as_str().to_owned(),
                value.to_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    let body = response
        .body_mut()
        .with_config()
        .limit(BODY_LIMIT)
        .read_to_vec()
        .map_err(|error| match error {
            ureq::Error::BodyExceedsLimit(_) => TOO_LARGE.to_owned(),
            other => other.to_string(),
        })?;
    Ok(Answer {
        status,
        headers,
        body,
    })
}

/// The `Authorization` header for one broker request: the token in hand while it is usable, a
/// freshly minted one the moment it is not, kept for the requests that follow.
fn authorize(open: &mut Broker) -> Result<String, String> {
    if let Some(token) = open
        .token
        .as_ref()
        .filter(|token| token.usable(Instant::now()))
    {
        return Ok(token.header());
    }
    let fresh = token::mint(&open.agent, &open.config)?;
    let header = fresh.header();
    open.token = Some(fresh);
    Ok(header)
}

/// The body of a 2xx answer as JSON (an empty body is `null`, text that is not JSON a string); any
/// other status as the message the user reads.
fn success_json(answer: &Answer) -> Result<Value, String> {
    if answer.ok() {
        let text = answer.text();
        return Ok(match serde_json::from_str(&text).ok() {
            Some(value) => value,
            None if answer.body.is_empty() => Value::Null,
            None => Value::String(text.into_owned()),
        });
    }
    Err(failure(answer))
}

/// What the user reads of an answer that is not a 2xx: the broker's `reason`, else the status and
/// the start of the body.
fn failure(answer: &Answer) -> String {
    let text = answer.text();
    if let Ok(body) = serde_json::from_str::<Value>(&text)
        && let Some(reason) = body["reason"].as_str()
    {
        return format!("{}: {reason}", answer.status);
    }
    format!("{}: {}", answer.status, excerpt(&text))
}

/// Reads the messages of one topic's page: the parts it is split over, and in each of them the walk
/// the page asked for. A broker hands out one message per request, so the walk is a request per
/// message and every message reaches the page while the ones behind it are still being read.
fn read_messages(
    open: &mut Broker,
    topic: &str,
    partitioned: bool,
    ask: Ask,
    query_id: u64,
    uplink: &Uplink<'_>,
) -> Result<u64, String> {
    let parts = if partitioned {
        body(open, &messages::partitions_request(topic))?["partitions"]
            .as_u64()
            .unwrap_or_default()
    } else {
        0
    };
    let mut read = 0;
    for part in messages::readable(topic, parts) {
        read += walk(open, &part, ask, query_id, uplink)?;
    }
    Ok(read)
}

/// One walk of one readable topic: at most `count` requests, each answer sent on its way, ending
/// where the topic ends, where the user stops the read, or where the broker refuses what the walk
/// did not expect. The cancel flag is read between requests, never in the middle of one.
fn walk(
    open: &mut Broker,
    topic: &str,
    ask: Ask,
    query_id: u64,
    uplink: &Uplink<'_>,
) -> Result<u64, String> {
    match ask {
        Ask::Latest(_) => walk_back(open, topic, ask.count(), query_id, uplink),
        Ask::Earliest(_) => walk_front(open, topic, ask.count(), query_id, uplink),
        Ask::From { at, .. } => walk_from(open, topic, at, ask.count(), query_id, uplink),
    }
}

/// The newest `count` messages of `topic`, counted back from its end: the broker answers its last
/// message for 1 and its one before for 2, and refuses a count before the topic's first message.
fn walk_back(
    open: &mut Broker,
    topic: &str,
    count: u32,
    query_id: u64,
    uplink: &Uplink<'_>,
) -> Result<u64, String> {
    let mut read = 0;
    for position in 1..=count {
        stopped(uplink)?;
        let Some(message) = step(open, &messages::latest_request(topic, position))? else {
            break;
        };
        if !ship(message, query_id, uplink) {
            return Ok(read);
        }
        read += 1;
    }
    Ok(read)
}

/// The oldest `count` messages of `topic`, counted forward from its start.
fn walk_front(
    open: &mut Broker,
    topic: &str,
    count: u32,
    query_id: u64,
    uplink: &Uplink<'_>,
) -> Result<u64, String> {
    let mut read = 0;
    let mut last: Option<Position> = None;
    for position in 1..=count {
        stopped(uplink)?;
        let Some(message) = step(open, &messages::earliest_request(topic, position))? else {
            break;
        };
        // Past its last message the broker keeps answering the same one: the walk is over when a
        // request brings the message the one before it brought.
        let at = messages::header_position(&message.id);
        if at.is_some() && at == last {
            break;
        }
        last = at;
        if !ship(message, query_id, uplink) {
            return Ok(read);
        }
        read += 1;
    }
    Ok(read)
}

/// The `count` messages of `topic` from `ms` on: the walk starts at the message the broker names for
/// that time and goes on entry by entry, hopping to the next ledger when the entries of this one run
/// out — a topic writes a new ledger long before it is read to its end.
fn walk_from(
    open: &mut Broker,
    topic: &str,
    ms: i64,
    count: u32,
    query_id: u64,
    uplink: &Uplink<'_>,
) -> Result<u64, String> {
    let mut at = position(open, &messages::start_request(topic, ms), "at that time")?;
    let end = position(open, &messages::end_request(topic), "as its last message")?;
    let mut read: u64 = 0;
    let mut published = ms;
    let mut last: Option<Position> = None;
    while read < count as u64 {
        stopped(uplink)?;
        let answer = request(open, &messages::entry_request(topic, at))?;
        if answer.ok() {
            let message = messages::message(&answer.headers, &answer.body);
            published = message.published_at.max(0);
            last = Some(at);
            at.entry += 1;
            read += 1;
            if !ship(message, query_id, uplink) {
                return Ok(read);
            }
            continue;
        }
        // A refused entry is not in this ledger. Asked at or after the topic's last message, that is
        // the end of the topic; asked in an earlier one, the topic rolls on to the next ledger, whose
        // first message at or after the last one read is where the walk goes on.
        if at.at_or_after(end) {
            break;
        }
        let hop = request(open, &messages::start_request(topic, published + 1))?;
        if !hop.ok() {
            if ended(&hop) {
                break;
            }
            return Err(failure(&hop));
        }
        match success_json(&hop)
            .ok()
            .and_then(|next| messages::answer_position(&next))
        {
            Some(next) if Some(next) != last && next.ledger > at.ledger => at = next,
            // A hop that names the ledger the walk just left, or one behind it, would walk the same
            // entries again: the read ends where it is.
            _ => break,
        }
    }
    Ok(read)
}

/// One request of a walk as the message it brings: None when the broker has no message at that
/// position, which is the end of the walk; any other refusal is the failure the user reads.
fn step(open: &mut Broker, req: &PulsarRequest) -> Result<Option<Message>, String> {
    let answer = request(open, req)?;
    if answer.ok() {
        return Ok(Some(messages::message(&answer.headers, &answer.body)));
    }
    if ended(&answer) {
        return Ok(None);
    }
    Err(failure(&answer))
}

/// The ledger and entry a `messageid` or `lastMessageId` answer names; a broker that names none has
/// no such message and the read says so.
fn position(open: &mut Broker, req: &PulsarRequest, why: &str) -> Result<Position, String> {
    let answer = body(open, req)?;
    messages::answer_position(&answer).ok_or_else(|| format!("the broker names no message {why}"))
}

/// The end of a walk: the broker has no message at the position it was asked for.
fn ended(answer: &Answer) -> bool {
    messages::past_the_end(answer.status, &answer.text())
}

/// One message as the event the page lists it under; false when the UI stopped listening.
fn ship(message: Message, query_id: u64, uplink: &Uplink<'_>) -> bool {
    uplink.send(Event::PulsarMessage { query_id, message })
}

/// The reason a walk stops where the user asked it to.
fn stopped(uplink: &Uplink<'_>) -> Result<(), String> {
    if uplink.cancel.load(Ordering::Relaxed) {
        Err(CANCELLED.to_owned())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::event::Item;
    use crate::engine::http::base64;
    use crate::pulsar::messages::MAX_PAYLOAD_BYTES;
    use crate::pulsar::tree::TopicDetail;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;
    use std::sync::mpsc::{self, RecvTimeoutError};

    /// How long the Pulsar thread may take to answer a command that needs no broker.
    const ANSWER_WITHIN: Duration = Duration::from_secs(5);

    /// One answer of a fake broker: its status, its body, and the headers it answers with.
    type Reply = (u16, String, Vec<(String, String)>);

    /// A one-shot broker answering every request with `status` and `body`, in order; the requests it
    /// read come back over the returned channel.
    fn fake_broker(answers: Vec<(u16, String)>) -> (PulsarConfig, mpsc::Receiver<String>) {
        let (config, seen, _) = broker(
            answers
                .into_iter()
                .map(|(status, body)| (status, body, Vec::new()))
                .collect(),
            false,
        );
        (config, seen)
    }

    /// A broker that answers each request only once the test sends on the returned channel: this is
    /// how a test stops a walk between two of its requests rather than in the middle of one.
    fn gated_broker(
        answers: Vec<Reply>,
    ) -> (PulsarConfig, mpsc::Receiver<String>, mpsc::Sender<()>) {
        broker(answers, true)
    }

    /// The broker behind both: one connection per answer, in order, each answer sent after the
    /// request that asked for it was read whole — and, when `gated`, after the test said so.
    fn broker(
        answers: Vec<Reply>,
        gated: bool,
    ) -> (PulsarConfig, mpsc::Receiver<String>, mpsc::Sender<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("free port");
        let port = listener.local_addr().expect("address").port();
        let (seen_tx, seen) = mpsc::channel();
        let (release_tx, release) = mpsc::channel();
        std::thread::spawn(move || {
            for (status, body, headers) in answers {
                let (mut stream, _) = listener.accept().expect("connection");
                let mut request = Vec::new();
                let mut buffer = [0u8; 4096];
                loop {
                    let read = stream.read(&mut buffer).expect("request");
                    if read == 0 {
                        break;
                    }
                    request.extend_from_slice(&buffer[..read]);
                    let text = String::from_utf8_lossy(&request);
                    if let Some(head) = text.find("\r\n\r\n") {
                        let length = text[..head]
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|value| value.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        if request.len() >= head + 4 + length {
                            break;
                        }
                    }
                }
                let _ = seen_tx.send(String::from_utf8_lossy(&request).into_owned());
                if gated && release.recv().is_err() {
                    break;
                }
                let mut head = format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n");
                for (name, value) in &headers {
                    head.push_str(&format!("{name}: {value}\r\n"));
                }
                head.push_str(&format!(
                    "Content-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                ));
                let _ = stream
                    .write_all(head.as_bytes())
                    .and_then(|()| stream.write_all(body.as_bytes()));
            }
        });
        (
            PulsarConfig {
                base_url: format!("http://127.0.0.1:{port}"),
                ..PulsarConfig::default()
            },
            seen,
            release_tx,
        )
    }

    /// A one-shot issuer answering every mint with `body`; the mints it saw come back over the channel.
    fn fake_issuer(body: &str) -> (String, mpsc::Receiver<String>) {
        fake_issuer_answering(vec![body.to_owned()])
    }

    /// A one-shot issuer answering the n-th mint with `bodies[n]` and every later mint with its last
    /// body; the mints it saw come back over the channel.
    fn fake_issuer_answering(bodies: Vec<String>) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("free port");
        let port = listener.local_addr().expect("address").port();
        let (seen_tx, seen) = mpsc::channel();
        std::thread::spawn(move || {
            for call in 0.. {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut request = Vec::new();
                let mut buffer = [0u8; 4096];
                loop {
                    let read = stream.read(&mut buffer).unwrap_or(0);
                    if read == 0 {
                        break;
                    }
                    request.extend_from_slice(&buffer[..read]);
                    let text = String::from_utf8_lossy(&request);
                    if let Some(head) = text.find("\r\n\r\n") {
                        let length = text[..head]
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|value| value.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        if request.len() >= head + 4 + length {
                            break;
                        }
                    }
                }
                let _ = seen_tx.send(String::from_utf8_lossy(&request).into_owned());
                let body = &bodies[call.min(bodies.len() - 1)];
                let head = format!(
                    "HTTP/1.1 200 X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream
                    .write_all(head.as_bytes())
                    .and_then(|()| stream.write_all(body.as_bytes()));
            }
        });
        (format!("http://127.0.0.1:{port}"), seen)
    }

    /// The events of one command until the one `last` accepts.
    fn events_until(worker: &PulsarHandle, last: impl Fn(&Event) -> bool) -> Vec<Event> {
        let mut events = Vec::new();
        loop {
            let event = worker.events.recv_timeout(ANSWER_WITHIN).expect("event");
            let done = last(&event);
            events.push(event);
            if done {
                return events;
            }
        }
    }

    fn ended(event: &Event) -> bool {
        matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. })
    }

    /// A worker connected to a fake broker that first answers the version request, then `answers`.
    fn connected(answers: Vec<(u16, &str)>) -> (PulsarHandle, mpsc::Receiver<String>) {
        let (worker, seen) = connected_with(
            answers
                .into_iter()
                .map(|(status, body)| (status, body.to_owned(), Vec::new()))
                .collect(),
        );
        (worker, seen)
    }

    /// [`connected`] with each answer's headers, which is how a message answer names its id and its
    /// publish time.
    fn connected_with(answers: Vec<Reply>) -> (PulsarHandle, mpsc::Receiver<String>) {
        let mut all = vec![(200, "4.0.4".to_owned(), Vec::new())];
        all.extend(answers);
        let (config, seen) = {
            let (config, seen, _) = broker(all, false);
            (config, seen)
        };
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        seen.recv_timeout(ANSWER_WITHIN).expect("version request");
        (worker, seen)
    }

    /// The answer of one message: `body` with the headers a broker answers a message with.
    fn message(id: &str, at: &str, body: &str) -> Reply {
        (
            200,
            body.to_owned(),
            vec![
                ("x-pulsar-message-id".to_owned(), id.to_owned()),
                ("x-pulsar-publish-time".to_owned(), at.to_owned()),
            ],
        )
    }

    /// The path of each request the broker was asked for, in the order it was asked.
    fn paths(seen: &mpsc::Receiver<String>, count: usize) -> Vec<String> {
        (0..count)
            .map(|_| {
                seen.recv_timeout(ANSWER_WITHIN)
                    .expect("a request")
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    }

    // The connection bar names the broker's version and the context is its URL with the tenant and
    // namespace filter: history is filed under that, and a banner without a version reads as a
    // connection to nothing.
    #[test]
    fn connect_names_the_version_and_the_scope() {
        let (mut config, seen) = fake_broker(vec![(200, "\"4.0.4\"".to_owned())]);
        config.tenant = "acerta".to_owned();
        config.namespace = "ce-calendar".to_owned();
        let base = config.base_url.clone();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();

        let events = events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        assert!(
            matches!(&events[0], Event::Connected { server } if server == "Pulsar 4.0.4"),
            "{events:?}"
        );
        assert!(matches!(&events[1], Event::ContextChanged(key)
            if key.server_name == base && key.database == "acerta/ce-calendar"));
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .expect("request")
                .starts_with("GET /admin/v2/brokers/version "),
        );
    }

    // A service-account profile authenticates to the issuer, not to the broker: without the minted
    // bearer the broker answers 401 to every request, and a broker that answers the version request
    // without one is a connection the user thinks is authenticated.
    #[test]
    fn connect_mints_a_token_and_sends_it_to_the_broker() {
        let (issuer, mints) = fake_issuer(r#"{"access_token":"tok","expires_in":3600}"#);
        let (mut config, seen) = fake_broker(vec![(200, "4.0.4".to_owned())]);
        config.issuer_url = issuer;
        config.client_id = "svc".to_owned();
        config.client_secret = "hunter2".to_owned();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));

        let mint = mints.recv_timeout(ANSWER_WITHIN).expect("mint");
        assert!(mint.starts_with("POST /access_token "), "{mint}");
        let broker_request = seen.recv_timeout(ANSWER_WITHIN).expect("request");
        assert!(
            broker_request.contains("authorization: Bearer tok"),
            "{broker_request}"
        );
    }

    // One token serves every request until it is nearly expired: minting per request costs a round
    // trip to the issuer for each node the tree opens.
    #[test]
    fn the_token_is_minted_once_for_the_requests_that_follow() {
        let (issuer, mints) = fake_issuer(r#"{"access_token":"tok","expires_in":3600}"#);
        let (mut config, _seen) = fake_broker(vec![
            (200, "4.0.4".to_owned()),
            (200, r#"["public"]"#.to_owned()),
            (200, r#"["public/default"]"#.to_owned()),
        ]);
        config.issuer_url = issuer;
        config.client_id = "svc".to_owned();
        config.client_secret = "hunter2".to_owned();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));

        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 1,
                script: "GET /admin/v2/tenants\nGET /admin/v2/namespaces/public".to_owned(),
            })
            .unwrap();
        assert!(matches!(
            events_until(&worker, ended).last().unwrap(),
            Event::QueryDone { total_rows: 2, .. }
        ));
        assert!(mints.recv_timeout(ANSWER_WITHIN).is_ok());
        assert!(matches!(
            mints.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // A broker that no longer accepts the token in hand (the issuer handed out a shorter one, the
    // role was changed) gets exactly one freshly minted attempt: never minting again leaves the
    // connection dead until the user reconnects, minting forever hides a service account the broker
    // will not take at all.
    #[test]
    fn a_refused_token_is_minted_once_more_and_then_reported() {
        let (issuer, mints) = fake_issuer(r#"{"access_token":"tok","expires_in":3600}"#);
        let (mut config, _seen) = fake_broker(vec![
            (200, "4.0.4".to_owned()),
            (401, r#"{"reason":"Authentication required"}"#.to_owned()),
            (200, r#"["public"]"#.to_owned()),
        ]);
        config.issuer_url = issuer;
        config.client_id = "svc".to_owned();
        config.client_secret = "hunter2".to_owned();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));

        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 2,
                script: "GET /admin/v2/tenants".to_owned(),
            })
            .unwrap();
        assert!(matches!(
            events_until(&worker, ended).last().unwrap(),
            Event::QueryDone { total_rows: 1, .. }
        ));
        assert!(mints.recv_timeout(ANSWER_WITHIN).is_ok());
        assert!(mints.recv_timeout(ANSWER_WITHIN).is_ok());
        assert!(matches!(
            mints.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // A broker that refuses the freshly minted token too is a service account it will never take:
    // retrying again would knock on the broker for every request of the tree.
    #[test]
    fn a_broker_that_refuses_the_new_token_fails_the_query_once() {
        let (issuer, mints) = fake_issuer(r#"{"access_token":"tok","expires_in":3600}"#);
        let (mut config, _seen) = fake_broker(vec![
            (200, "4.0.4".to_owned()),
            (401, r#"{"reason":"no"}"#.to_owned()),
            (401, r#"{"reason":"no"}"#.to_owned()),
        ]);
        config.issuer_url = issuer;
        config.client_id = "svc".to_owned();
        config.client_secret = "hunter2".to_owned();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));

        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 3,
                script: "GET /admin/v2/tenants".to_owned(),
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert!(
            matches!(&events.last().unwrap(), Event::QueryFailed { query_id: 3, message }
                if message.contains("refused this service account")),
            "{events:?}"
        );
        assert!(mints.recv_timeout(ANSWER_WITHIN).is_ok());
        assert!(mints.recv_timeout(ANSWER_WITHIN).is_ok());
        assert!(matches!(
            mints.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // A host that answers nothing has to reach the user as a failure naming the host: a message
    // without it reads as a broker that refused, and the user checks the wrong thing.
    #[test]
    fn connect_to_a_closed_port_names_the_broker() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(PulsarConfig {
                base_url: "http://127.0.0.1:1".to_owned(),
                ..PulsarConfig::default()
            }))
            .unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).expect("event"),
            Event::ConnectFailed { message } if message.contains("127.0.0.1:1")
        ),);
    }

    // A token whose lifetime ran out is minted again and the broker gets the new bearer: one that is
    // kept past its lifetime answers 401 on every request after the first.
    #[test]
    fn a_token_past_its_lifetime_is_minted_again() {
        let (issuer, mints) = fake_issuer_answering(vec![
            r#"{"access_token":"tok-1","expires_in":1}"#.to_owned(),
            r#"{"access_token":"tok-2","expires_in":3600}"#.to_owned(),
        ]);
        let (mut config, seen) = fake_broker(vec![
            (200, "4.0.4".to_owned()),
            (200, r#"["public"]"#.to_owned()),
            (200, r#"["public/default"]"#.to_owned()),
        ]);
        config.issuer_url = issuer;
        config.client_id = "svc".to_owned();
        config.client_secret = "hunter2".to_owned();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        assert!(
            mints.recv_timeout(ANSWER_WITHIN).is_ok(),
            "the connect minted one"
        );

        // The one-second token is due again after half its lifetime.
        std::thread::sleep(Duration::from_millis(1_100));
        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 1,
                script: "GET /admin/v2/tenants\nGET /admin/v2/namespaces/public".to_owned(),
            })
            .unwrap();
        assert!(
            matches!(
                events_until(&worker, ended).last().unwrap(),
                Event::QueryDone { total_rows: 2, .. }
            ),
            "the query after the lifetime ran"
        );
        assert!(
            mints.recv_timeout(ANSWER_WITHIN).is_ok(),
            "the request past the lifetime minted again"
        );
        assert!(
            matches!(
                mints.recv_timeout(Duration::from_millis(300)),
                Err(RecvTimeoutError::Timeout)
            ),
            "the request behind it reused the new token"
        );

        let asked: Vec<String> = (0..3)
            .filter_map(|_| seen.recv_timeout(ANSWER_WITHIN).ok())
            .collect();
        assert!(
            asked.iter().any(|r| r.contains("Bearer tok-1")),
            "{asked:?}"
        );
        assert!(
            asked.iter().any(|r| r.contains("Bearer tok-2")),
            "{asked:?}"
        );
    }

    // What the user reads of a connection that failed names the broker and its refusal, never what
    // was sent to get in: the client secret, its basic-auth form and the bearer it minted stay out of
    // the app's log and off the screen.
    #[test]
    fn a_failed_connection_never_repeats_the_secret_or_the_bearer() {
        let (issuer, _mints) = fake_issuer(r#"{"access_token":"tok-abc123","expires_in":3600}"#);
        let (mut config, _seen) = fake_broker(vec![
            (401, r#"{"reason":"Authentication required"}"#.to_owned()),
            (401, r#"{"reason":"Authentication required"}"#.to_owned()),
        ]);
        config.issuer_url = issuer;
        config.client_id = "ce-pulsar-dashboard-service".to_owned();
        config.client_secret = "hunter2".to_owned();
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        let events = events_until(&worker, |e| {
            matches!(e, Event::ConnectFailed { .. } | Event::Connected { .. })
        });

        let text = format!("{events:?}");
        assert!(
            matches!(events.last(), Some(Event::ConnectFailed { .. })),
            "{text}"
        );
        assert!(!text.contains("hunter2"), "{text}");
        assert!(!text.contains("tok-abc123"), "{text}");
        assert!(
            !text.contains(&base64(b"ce-pulsar-dashboard-service:hunter2")),
            "{text}"
        );
    }

    // A broker or proxy answering with a redirect is not followed: the gate judged the path the user
    // typed, and the target of a 3xx is a path nobody judged — it could be the subscription peek or a
    // call of another API version. It reaches the user as the status it is.
    #[test]
    fn a_redirect_is_a_status_and_is_never_followed() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("free port");
        let port = listener.local_addr().expect("address").port();
        let (seen_tx, seen) = mpsc::channel();
        std::thread::spawn(move || {
            for _ in 0.. {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut request = Vec::new();
                let mut buffer = [0u8; 4096];
                while let Ok(read) = stream.read(&mut buffer) {
                    if read == 0 {
                        break;
                    }
                    request.extend_from_slice(&buffer[..read]);
                    if String::from_utf8_lossy(&request).contains("\r\n\r\n") {
                        break;
                    }
                }
                let _ = seen_tx.send(String::from_utf8_lossy(&request).into_owned());
                let _ = stream.write_all(
                    "HTTP/1.1 307 X\r\nLocation: /admin/v3/tenants\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .as_bytes(),
                );
            }
        });
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(PulsarConfig {
                base_url: format!("http://127.0.0.1:{port}"),
                ..PulsarConfig::default()
            }))
            .unwrap();
        let events = events_until(&worker, |e| {
            matches!(e, Event::ConnectFailed { .. } | Event::Connected { .. })
        });

        let message = match events.last() {
            Some(Event::ConnectFailed { message }) => message,
            other => panic!("a redirect is a failure, not a version: {other:?}"),
        };
        assert!(message.contains("307"), "{message}");
        assert!(
            seen.recv_timeout(ANSWER_WITHIN).is_ok(),
            "the broker was asked once"
        );
        assert!(
            matches!(
                seen.recv_timeout(Duration::from_millis(300)),
                Err(RecvTimeoutError::Timeout)
            ),
            "the redirect target was never fetched"
        );
    }

    // A host that takes the socket and answers nothing fails within its budget, naming the host: a
    // proxy that is up but stuck would else leave the profile spinning without a reason, and a
    // timeout that was dropped from the agent is invisible until the user closes the window.
    #[test]
    fn a_broker_that_stays_silent_fails_within_its_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("free port");
        let port = listener.local_addr().expect("address").port();
        std::thread::spawn(move || {
            let mut unanswered = Vec::new();
            while let Ok(stream) = listener.accept() {
                unanswered.push(stream);
            }
        });
        let started = Instant::now();
        let error = test_connect_within(
            PulsarConfig {
                base_url: format!("http://127.0.0.1:{port}"),
                client_secret: "hunter2".to_owned(),
                ..PulsarConfig::default()
            },
            Duration::from_secs(1),
        )
        .expect_err("the listener never answers");
        let elapsed = started.elapsed();

        assert!(error.contains(&format!("127.0.0.1:{port}")), "{error}");
        assert!(error.contains("no answer from"), "{error}");
        assert!(!error.contains("hunter2"), "{error}");
        assert!(elapsed < Duration::from_secs(5), "{elapsed:?}");
    }

    // The gate runs on every request the thread sends, console ones included: a write typed in the
    // editor must never reach the broker, and the request after it must not go out either.
    #[test]
    fn a_request_off_the_list_is_refused_and_skips_the_rest() {
        let (worker, seen) = connected(vec![(200, r#"["public"]"#)]);
        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 4,
                script: "DELETE /admin/v2/persistent/public/default/one\nGET /admin/v2/tenants"
                    .to_owned(),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        assert_eq!(events.len(), 1);
        assert!(
            matches!(&events[0], Event::QueryFailed { query_id: 4, message }
                if message.starts_with("read-only connection: ")),
            "{events:?}"
        );
        assert!(matches!(
            seen.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // A GET on a path nobody named — the subscription peek, which can create a subscription — is
    // refused the same way: the list fails closed, it does not only block the four write methods.
    #[test]
    fn a_get_off_the_list_never_reaches_the_broker() {
        // The broker stays on the port with one answer it is never asked for.
        let (worker, seen) = connected(vec![(500, "never asked")]);
        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 5,
                script: "GET /admin/v2/persistent/public/default/one/subscription/s/position/1"
                    .to_owned(),
            })
            .unwrap();

        assert!(matches!(
            events_until(&worker, ended).last().unwrap(),
            Event::QueryFailed { message, .. }
                if message.contains("is not on the read-only list")
        ));
        assert!(matches!(
            seen.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // Every answer of a script becomes its own set, numbered on across requests, and QueryDone
    // counts the rows of all of them: a grid that shows only the last answer loses the first.
    #[test]
    fn execute_shapes_every_answer_and_counts_all_rows() {
        let (worker, seen) = connected(vec![
            (200, r#"["public","pulsar"]"#),
            (200, r#"{"ce-pulsar-dashboard-service":["consume"]}"#),
        ]);
        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 6,
                script:
                    "GET /admin/v2/tenants\nGET /admin/v2/namespaces/public/default/permissions"
                        .to_owned(),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let sets: Vec<usize> = events
            .iter()
            .filter_map(|event| match event {
                Event::ResultStarted { set_index, .. } => Some(*set_index),
                _ => None,
            })
            .collect();
        assert_eq!(sets, [0, 1]);
        assert!(
            matches!(
                events.last().unwrap(),
                Event::QueryDone {
                    query_id: 6,
                    total_rows: 3,
                    ..
                }
            ),
            "{events:?}"
        );
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .expect("request")
                .starts_with("GET /admin/v2/tenants ")
        );
    }

    // A broker answer that is not a 2xx has to fail the query with the broker's own reason: shown
    // as an empty result, the user reads a topic that does not exist as a topic without messages.
    #[test]
    fn a_broker_refusal_reaches_the_user_as_the_broker_reason() {
        let (worker, _seen) = connected(vec![(404, r#"{"reason":"Topic doesn't exist"}"#)]);
        worker
            .commands
            .send(PulsarCommand::Execute {
                query_id: 7,
                script: "GET /admin/v2/persistent/public/default/nope/stats".to_owned(),
            })
            .unwrap();

        assert!(matches!(
            events_until(&worker, ended).last().unwrap(),
            Event::QueryFailed { message, .. } if message == "404: Topic doesn't exist"
        ));
    }

    // A tree node whose answer is filed under another node, or never sent at all, leaves the tree
    // spinning on a broker that did answer.
    #[test]
    fn a_listed_node_comes_back_with_the_brokers_names_under_it() {
        let (worker, seen) = connected(vec![(200, r#"["public","pulsar"]"#)]);
        worker
            .commands
            .send(PulsarCommand::List {
                request_id: 8,
                node: TopicNode::Tenants,
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).expect("event");
        let Event::PulsarListed {
            request_id,
            node,
            answer,
        } = event
        else {
            panic!("the tenants come back listed: {event:?}");
        };
        assert_eq!(request_id, 8);
        assert_eq!(node, TopicNode::Tenants);
        assert_eq!(
            answer,
            TopicAnswer::Children(vec![
                Item {
                    name: "public".to_owned(),
                    detail: String::new()
                },
                Item {
                    name: "pulsar".to_owned(),
                    detail: String::new()
                },
            ])
        );
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .expect("request")
                .starts_with("GET /admin/v2/tenants "),
        );
    }

    // A partitioned topic answers its bare name with "Topic not found": stats asked of the name the
    // tree holds are a topic that does not exist, and a subscription spread over the partitions that
    // is not summed reads as a topic with a fraction of its backlog.
    #[test]
    fn a_topic_reads_its_stats_of_its_partitions_and_sums_them() {
        let (worker, seen) = connected(vec![
            (200, r#"{"partitions":2,"deleted":false}"#),
            (
                200,
                r#"{"subscriptions":{"s1":{"msgBacklog":3,"consumers":[{}]}}}"#,
            ),
            (
                200,
                r#"{"subscriptions":{"s1":{"msgBacklog":2,"numberOfConsumers":1},"dlq":{"msgBacklog":1}}}"#,
            ),
        ]);
        worker
            .commands
            .send(PulsarCommand::List {
                request_id: 9,
                node: TopicNode::Topic {
                    topic: "public/default/orders".to_owned(),
                },
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).expect("event");
        let Event::PulsarListed {
            answer: TopicAnswer::Topic(detail),
            ..
        } = event
        else {
            panic!("the topic comes back with its detail: {event:?}");
        };
        assert_eq!(
            detail,
            TopicDetail {
                partitions: 2,
                backlog: 6,
                subscriptions: vec![
                    Item {
                        name: "dlq".to_owned(),
                        detail: "backlog 1 · consumers 0".to_owned()
                    },
                    Item {
                        name: "s1".to_owned(),
                        detail: "backlog 5 · consumers 2".to_owned()
                    },
                ],
            }
        );
        let asked: Vec<String> = (0..3)
            .map(|_| seen.recv_timeout(ANSWER_WITHIN).expect("request"))
            .collect();
        assert!(
            asked.iter().any(|request| request
                .starts_with("GET /admin/v2/persistent/public/default/orders/partitions ")),
            "{asked:?}"
        );
        assert!(
            asked.iter().any(|request| {
                request.starts_with(
                    "GET /admin/v2/persistent/public/default/orders-partition-0/stats ",
                )
            }),
            "{asked:?}"
        );
        assert!(
            asked.iter().any(|request| {
                request.starts_with(
                    "GET /admin/v2/persistent/public/default/orders-partition-1/stats ",
                )
            }),
            "{asked:?}"
        );
    }

    // A topic page that asks a partitioned topic's bare name gets "Topic not found", and one that
    // asks every partition separately holds the broker thread for sums the broker hands out ready.
    #[test]
    fn a_topic_page_asks_one_stats_request_and_answers_its_figures() {
        let (worker, seen) = connected(vec![(
            200,
            r#"{"msgRateIn":2.5,"storageSize":4096,
                 "subscriptions":{"s1":{"type":"Exclusive","msgBacklog":5,"numberOfConsumers":0}},
                 "partitions":{"persistent://public/default/orders-partition-0":{},
                               "persistent://public/default/orders-partition-1":{}}}"#,
        )]);
        worker
            .commands
            .send(PulsarCommand::Stats {
                query_id: 4,
                topic: "public/default/orders".to_owned(),
                partitioned: true,
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let Event::PulsarStats { query_id, stats } = &events[0] else {
            panic!("the topic's figures come back: {events:?}");
        };
        assert_eq!(*query_id, 4);
        assert_eq!(stats.topic, "public/default/orders");
        assert_eq!(stats.partitions, 2);
        assert_eq!(stats.rate_in, 2.5);
        assert_eq!(stats.storage, 4096);
        assert_eq!(stats.subscriptions[0].kind, "Exclusive");
        assert!(stats.read_at > 0, "the page says when its figures are of");
        assert!(
            matches!(events[1], Event::QueryDone { query_id: 4, .. }),
            "{events:?}"
        );

        let request = seen.recv_timeout(ANSWER_WITHIN).expect("request");
        assert!(
            request
                .starts_with("GET /admin/v2/persistent/public/default/orders/partitioned-stats "),
            "{request}"
        );
        assert!(
            seen.recv_timeout(Duration::from_millis(200)).is_err(),
            "one stats request, not one per partition"
        );
    }

    // A topic page that never asks for the schema, or asks it on a path the broker does not answer,
    // shows no definition at all: the read is one GET on the schema endpoint, and its answer is the
    // kind, the version and the definition the Schema tab shows.
    #[test]
    fn a_topic_schema_is_one_get_answered_with_its_definition() {
        let (worker, seen) = connected(vec![(
            200,
            r#"{"version":3,"type":"AVRO","timestamp":1794922098390,
                 "data":"{\"type\":\"record\",\"name\":\"A\",\"fields\":[]}","properties":{}}"#,
        )]);
        worker
            .commands
            .send(PulsarCommand::Schema {
                topic: "public/default/orders".to_owned(),
            })
            .unwrap();

        let Event::PulsarSchema { topic, schema } =
            worker.events.recv_timeout(ANSWER_WITHIN).expect("event")
        else {
            panic!("the topic's schema comes back");
        };
        assert_eq!(topic, "public/default/orders");
        let schema = schema.as_ref().expect("the broker answered a schema");
        assert_eq!(schema.kind, schema::SchemaKind::Avro);
        assert_eq!(schema.version, 3);
        assert!(schema.definition.contains('\n'), "{}", schema.definition);

        let request = seen.recv_timeout(ANSWER_WITHIN).expect("request");
        assert!(
            request.starts_with("GET /admin/v2/schemas/public/default/orders/schema "),
            "{request}"
        );
    }

    // A broker that holds no schema for a topic refuses the read with "Schema not found": the page
    // shows the payloads as they are and must not read that as a failure, while a broker that really
    // fails has to be told to the user rather than answer "no schema".
    #[test]
    fn no_schema_is_an_answer_and_a_refusal_is_a_failure() {
        let (worker, _seen) = connected(vec![(404, r#"{"reason":"Schema not found"}"#)]);
        worker
            .commands
            .send(PulsarCommand::Schema {
                topic: "public/default/orders".to_owned(),
            })
            .unwrap();
        let Event::PulsarSchema { schema, .. } =
            worker.events.recv_timeout(ANSWER_WITHIN).expect("event")
        else {
            panic!("a topic without a schema is answered, not refused");
        };
        assert!(schema.is_none(), "the broker holds none");

        let (worker, _seen) = connected(vec![(500, r#"{"reason":"Internal server error"}"#)]);
        worker
            .commands
            .send(PulsarCommand::Schema {
                topic: "public/default/orders".to_owned(),
            })
            .unwrap();
        let Event::PulsarSchemaFailed { message, .. } =
            worker.events.recv_timeout(ANSWER_WITHIN).expect("event")
        else {
            panic!("a refused read is a failure");
        };
        assert!(message.contains("Internal server error"), "{message}");
    }

    // A walk of a topic's messages is one request per message on the endpoints the read-only list
    // names — never the subscription peek, which can create a subscription — and every message
    // reaches the page while the ones behind it are still being read.
    #[test]
    fn a_message_read_asks_one_request_per_message_and_streams_each_back() {
        let (worker, seen) = connected_with(vec![
            message("247:4", "2026-11-17T07:24:58.105Z", "agreement-5"),
            message("247:3", "2026-11-17T07:24:58.104Z", "agreement-4"),
            message("247:2", "2026-11-17T07:24:58.103Z", "agreement-3"),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::Latest(3),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let held: Vec<(String, String, i64)> = events
            .iter()
            .filter_map(|event| match event {
                Event::PulsarMessage { message, .. } => Some((
                    message.id.clone(),
                    String::from_utf8_lossy(&message.payload).into_owned(),
                    message.published_at,
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            held,
            [
                (
                    "247:4".to_owned(),
                    "agreement-5".to_owned(),
                    1_794_900_298_105
                ),
                (
                    "247:3".to_owned(),
                    "agreement-4".to_owned(),
                    1_794_900_298_104
                ),
                (
                    "247:2".to_owned(),
                    "agreement-3".to_owned(),
                    1_794_900_298_103
                ),
            ]
        );
        assert!(
            matches!(
                events.last().unwrap(),
                Event::QueryDone { total_rows: 3, .. }
            ),
            "{events:?}"
        );
        assert_eq!(
            paths(&seen, 3),
            [
                "/admin/v2/persistent/public/default/orders/examinemessage?initialPosition=latest&messagePosition=1",
                "/admin/v2/persistent/public/default/orders/examinemessage?initialPosition=latest&messagePosition=2",
                "/admin/v2/persistent/public/default/orders/examinemessage?initialPosition=latest&messagePosition=3",
            ]
        );
    }

    // A walk stops where the topic stops: the broker answers a position before its first message
    // with an error that is the end of the walk, not a failure the user reads — a topic of two
    // messages asked for five is a page of two, not a failed read.
    #[test]
    fn a_walk_stops_where_the_broker_has_no_more_messages() {
        let (worker, seen) = connected_with(vec![
            message("247:1", "2026-11-17T07:24:58.104Z", "b"),
            message("247:0", "2026-11-17T07:24:58.103Z", "a"),
            (
                500,
                r#"{"reason":"Incorrect parameter input error code: -14"}"#.to_owned(),
                Vec::new(),
            ),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::Latest(5),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::PulsarMessage { .. }))
                .count(),
            2,
            "{events:?}"
        );
        assert!(
            matches!(
                events.last().unwrap(),
                Event::QueryDone { total_rows: 2, .. }
            ),
            "the end of the topic is not a failure: {events:?}"
        );
        assert_eq!(paths(&seen, 3).len(), 3);
    }

    // Stop is honoured between two requests: the message already read stays on the page and the next
    // request never goes out — a walk that only stops once its current request ended would have the
    // user wait for a broker that is already answering.
    #[test]
    fn stop_between_two_requests_keeps_what_was_already_read() {
        let (config, seen, release) = gated_broker(vec![
            (200, "4.0.4".to_owned(), Vec::new()),
            message("247:4", "2026-11-17T07:24:58.105Z", "agreement-5"),
            message("247:3", "2026-11-17T07:24:58.104Z", "agreement-4"),
        ]);
        let worker = spawn(|| {});
        worker
            .commands
            .send(PulsarCommand::Connect(config))
            .unwrap();
        seen.recv_timeout(ANSWER_WITHIN).expect("the version ask");
        release.send(()).expect("the version answer");
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));

        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::Latest(2),
            })
            .unwrap();
        seen.recv_timeout(ANSWER_WITHIN)
            .expect("the first message ask");
        worker.cancel.store(true, Ordering::Relaxed);
        release.send(()).expect("the answer goes out");

        let events = events_until(&worker, ended);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::PulsarMessage { .. }))
                .count(),
            1,
            "the message already read is on the page: {events:?}"
        );
        assert!(
            matches!(&events.last().unwrap(), Event::QueryFailed { message, .. }
                if message == CANCELLED),
            "{events:?}"
        );
        assert!(
            seen.recv_timeout(Duration::from_millis(200)).is_err(),
            "the next request never went out"
        );
    }

    // A read from a time starts where the broker says that time is, and walks forward from there: a
    // walk that started at the topic's first message would read a topic of a thousand messages to
    // reach the hundred the user asked for.
    #[test]
    fn a_read_from_a_time_walks_forward_from_the_message_the_broker_names() {
        let (worker, seen) = connected_with(vec![
            (
                200,
                r#"{"ledgerId":247,"entryId":3}"#.to_owned(),
                Vec::new(),
            ),
            (
                200,
                r#"{"ledgerId":247,"entryId":5}"#.to_owned(),
                Vec::new(),
            ),
            message("247:3", "2026-11-17T07:24:58.003Z", "c"),
            message("247:4", "2026-11-17T07:24:58.004Z", "d"),
            message("247:5", "2026-11-17T07:24:58.005Z", "e"),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::From {
                    at: 1_794_900_298_003,
                    count: 5,
                },
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let ids: Vec<String> = events
            .iter()
            .filter_map(|event| match event {
                Event::PulsarMessage { message, .. } => Some(message.id.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            ids,
            ["247:3".to_owned(), "247:4".to_owned(), "247:5".to_owned()]
        );
        assert_eq!(
            paths(&seen, 5),
            [
                "/admin/v2/persistent/public/default/orders/messageid/1794900298003",
                "/admin/v2/persistent/public/default/orders/lastMessageId",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/3",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/4",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/5",
            ]
        );
    }

    // A topic writes a new ledger long before it is read to its end: a walk forward that stops at
    // the last entry of the ledger it started in leaves every message after that ledger unread, so
    // it hops to the ledger the broker names for the moment just after the last message it read.
    #[test]
    fn a_read_from_a_time_walks_on_into_the_next_ledger() {
        let (worker, seen) = connected_with(vec![
            (
                200,
                r#"{"ledgerId":247,"entryId":4}"#.to_owned(),
                Vec::new(),
            ),
            (
                200,
                r#"{"ledgerId":248,"entryId":1}"#.to_owned(),
                Vec::new(),
            ),
            message("247:4", "2026-11-17T07:24:58.004Z", "d"),
            (
                404,
                r#"{"reason":"Topic persistent://public/default/orders not found"}"#.to_owned(),
                Vec::new(),
            ),
            (
                200,
                r#"{"ledgerId":248,"entryId":0}"#.to_owned(),
                Vec::new(),
            ),
            message("248:0", "2026-11-17T07:24:59.000Z", "f"),
            message("248:1", "2026-11-17T07:24:59.001Z", "g"),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::From {
                    at: 1_794_900_298_004,
                    count: 5,
                },
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let ids: Vec<String> = events
            .iter()
            .filter_map(|event| match event {
                Event::PulsarMessage { message, .. } => Some(message.id.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            ids,
            ["247:4".to_owned(), "248:0".to_owned(), "248:1".to_owned(),]
        );
        assert_eq!(
            paths(&seen, 7),
            [
                "/admin/v2/persistent/public/default/orders/messageid/1794900298004",
                "/admin/v2/persistent/public/default/orders/lastMessageId",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/4",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/5",
                "/admin/v2/persistent/public/default/orders/messageid/1794900298005",
                "/admin/v2/persistent/public/default/orders/ledger/248/entry/0",
                "/admin/v2/persistent/public/default/orders/ledger/248/entry/1",
            ]
        );
    }

    // Past its last message the broker keeps answering the same one: a walk from the start that
    // counted only its requests lists that last message again and again in the page.
    #[test]
    fn a_walk_from_the_start_stops_when_the_broker_repeats_its_last_message() {
        let (worker, seen) = connected_with(vec![
            message("247:0", "2026-11-17T07:24:58.001Z", "a"),
            message("247:1", "2026-11-17T07:24:58.002Z", "b"),
            message("247:1", "2026-11-17T07:24:58.002Z", "b"),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::Earliest(5),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::PulsarMessage { .. }))
                .count(),
            2,
            "{events:?}"
        );
        assert!(
            matches!(
                events.last().unwrap(),
                Event::QueryDone { total_rows: 2, .. }
            ),
            "{events:?}"
        );
        assert_eq!(paths(&seen, 3).len(), 3);
    }

    // A walk forward stops where the topic's last message is: a refused entry in the ledger that
    // holds it is the end of the topic, and a walk that asked the broker for one more entry would
    // never end on a topic that is still being written to.
    #[test]
    fn a_walk_from_a_time_stops_at_the_entry_the_topic_ends_with() {
        let (worker, seen) = connected_with(vec![
            (
                200,
                r#"{"ledgerId":247,"entryId":2}"#.to_owned(),
                Vec::new(),
            ),
            (
                200,
                r#"{"ledgerId":247,"entryId":3}"#.to_owned(),
                Vec::new(),
            ),
            message("247:2", "2026-11-17T07:24:58.002Z", "c"),
            (
                500,
                r#"{"reason":"Incorrect parameter input error code: -14"}"#.to_owned(),
                Vec::new(),
            ),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::From {
                    at: 1_794_900_298_002,
                    count: 5,
                },
            })
            .unwrap();

        let events = events_until(&worker, ended);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::PulsarMessage { .. }))
                .count(),
            1,
            "{events:?}"
        );
        assert!(
            matches!(
                events.last().unwrap(),
                Event::QueryDone { total_rows: 1, .. }
            ),
            "{events:?}"
        );
        assert_eq!(
            paths(&seen, 4),
            [
                "/admin/v2/persistent/public/default/orders/messageid/1794900298002",
                "/admin/v2/persistent/public/default/orders/lastMessageId",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/2",
                "/admin/v2/persistent/public/default/orders/ledger/247/entry/3",
            ],
            "the walk stops at the topic's last message and asks for no ledger after it"
        );
    }

    // A hop to the next ledger that names the ledger the walk just left would walk the same entries
    // again: the broker's `messageid` answer for the moment after the last message read can be that
    // very message, and a walk that followed it would never end.
    #[test]
    fn a_walk_from_a_time_stops_when_the_next_ledger_never_comes() {
        let (worker, seen) = connected_with(vec![
            (
                200,
                r#"{"ledgerId":247,"entryId":2}"#.to_owned(),
                Vec::new(),
            ),
            (
                200,
                r#"{"ledgerId":249,"entryId":0}"#.to_owned(),
                Vec::new(),
            ),
            message("247:2", "2026-11-17T07:24:58.002Z", "c"),
            (
                404,
                r#"{"reason":"Topic persistent://public/default/orders not found"}"#.to_owned(),
                Vec::new(),
            ),
            (
                200,
                r#"{"ledgerId":247,"entryId":3}"#.to_owned(),
                Vec::new(),
            ),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::From {
                    at: 1_794_900_298_002,
                    count: 5,
                },
            })
            .unwrap();

        let events = events_until(&worker, ended);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::PulsarMessage { .. }))
                .count(),
            1,
            "{events:?}"
        );
        assert!(
            matches!(
                events.last().unwrap(),
                Event::QueryDone { total_rows: 1, .. }
            ),
            "{events:?}"
        );
        assert_eq!(paths(&seen, 5).len(), 5);
        assert!(
            seen.recv_timeout(Duration::from_millis(200)).is_err(),
            "the walk ends rather than walking the same ledger again"
        );
    }

    // A payload bigger than the walk keeps has to reach the page as what it is: the broker answers
    // the whole body, the walk cuts it at its own limit and names the size it read — a walk that cut
    // the body before measuring it shows a megabyte of a three-megabyte message as a whole one.
    #[test]
    fn a_walk_cuts_a_payload_the_broker_handed_whole() {
        let body = "x".repeat(2 * MAX_PAYLOAD_BYTES);
        let (worker, _seen) =
            connected_with(vec![message("247:0", "2026-11-17T07:24:58.001Z", &body)]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: false,
                ask: Ask::Earliest(1),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let held = events.iter().find_map(|event| match event {
            Event::PulsarMessage { message, .. } => Some(message),
            _ => None,
        });
        let Some(held) = held else {
            panic!("the message reaches the page: {events:?}")
        };
        assert_eq!(held.payload.len(), MAX_PAYLOAD_BYTES);
        assert_eq!(held.size, body.len() as u64, "the broker's whole body");
    }

    // A topic split over partitions holds no messages of its own: a walk of its name reads a topic
    // the broker answers with "not found", so the walk asks how many parts there are and then each
    // one of them.
    #[test]
    fn a_partitioned_topic_is_walked_part_by_part() {
        let (worker, seen) = connected_with(vec![
            (200, r#"{"partitions":2}"#.to_owned(), Vec::new()),
            message("247:0", "2026-11-17T07:24:58.001Z", "p0"),
            message("247:1", "2026-11-17T07:24:58.002Z", "p1"),
        ]);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: "public/default/orders".to_owned(),
                partitioned: true,
                ask: Ask::Earliest(1),
            })
            .unwrap();

        let events = events_until(&worker, ended);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::PulsarMessage { .. }))
                .count(),
            2,
            "{events:?}"
        );
        assert_eq!(
            paths(&seen, 3),
            [
                "/admin/v2/persistent/public/default/orders/partitions",
                "/admin/v2/persistent/public/default/orders-partition-0/examinemessage?initialPosition=earliest&messagePosition=1",
                "/admin/v2/persistent/public/default/orders-partition-1/examinemessage?initialPosition=earliest&messagePosition=1",
            ]
        );
    }
}
