//! Loads the business demo data (`demo_shop`) into the local test servers named by the environment.
//!
//! An engine is seeded when its `<ENGINE>_TEST_PORT` is set; the others are reported as skipped.
//! Variables per engine (`MSSQL`, `REDIS`, `ES`): `_TEST_HOST` (default `127.0.0.1`),
//! `_TEST_PORT`, `_TEST_PASSWORD`. Every target is checked before anything is connected to.

use std::process::ExitCode;
use std::time::Duration;

use chrono::{Duration as Span, NaiveDate, NaiveDateTime, NaiveTime};
use osprey::kv::protocol::KvConfig;
use osprey::sql::batch::split_batches;
use serde_json::{Value, json};
use tiberius::{AuthMethod, Client, Config, EncryptionLevel};
use tokio::net::TcpStream;
use tokio_util::compat::TokioAsyncWriteCompatExt;

/// The SQL script of the business demo data, `GO`-separated.
const DEMO_SQL: &str = include_str!("../tests/fixtures/demo_shop.sql");
/// The only hosts the seeder writes to.
const LOOPBACK: [&str; 3] = ["127.0.0.1", "localhost", "::1"];
/// The port of a SQL Server tunnel to a real server: never written to.
const FORBIDDEN_PORT: u16 = 1433;
/// Customers in the SQL table and the Elasticsearch index.
const CUSTOMERS: usize = 2000;
/// Orders in the Elasticsearch index.
const ES_ORDERS: usize = 20_000;
/// Documents per `_bulk` request.
const BULK_CHUNK: usize = 2000;
/// Cities the customers live in, in turn.
const CITIES: [&str; 7] = [
    "Gent",
    "Antwerpen",
    "Brussel",
    "Leuven",
    "Brugge",
    "Liège",
    "Namur",
];
/// SKUs of the demo products.
const SKUS: [&str; 8] = [
    "BK-001", "BK-002", "HL-010", "LK-020", "LT-030", "BT-040", "KT-050", "ZD-060",
];
/// Order states of the Elasticsearch index.
const STATUSES: [&str; 4] = ["open", "paid", "shipped", "cancelled"];

/// A test server the seeder writes to.
struct Target {
    host: String,
    port: u16,
    password: String,
}

/// The engines the seeder can load, each named by its environment variable prefix.
#[derive(Clone, Copy)]
enum Engine {
    Mssql,
    Redis,
    Es,
}

impl Engine {
    /// The engines in seeding order.
    const ALL: [Engine; 3] = [Engine::Mssql, Engine::Redis, Engine::Es];

    /// The prefix of the engine's `_TEST_*` variables.
    fn prefix(self) -> &'static str {
        match self {
            Engine::Mssql => "MSSQL",
            Engine::Redis => "REDIS",
            Engine::Es => "ES",
        }
    }

    /// Loads the engine's demo data and describes what is there afterwards.
    fn seed(self, target: &Target) -> Result<String, String> {
        match self {
            Engine::Mssql => seed_sql(target),
            Engine::Redis => seed_redis(target),
            Engine::Es => seed_es(target),
        }
    }
}

/// Refuses a host other than loopback and the port of the client tunnel.
fn check_target(host: &str, port: u16) -> Result<(), String> {
    if !LOOPBACK.contains(&host) {
        return Err(format!("host {host} is not a local test server"));
    }
    if port == FORBIDDEN_PORT {
        return Err(format!("port {port} is a tunnel to a real server"));
    }
    Ok(())
}

/// The target of `prefix` (`MSSQL`, `REDIS`, `ES`) as `var` answers: `Ok(None)` when its port is not
/// set, `Err` naming the variable when a value is unusable.
fn target(prefix: &str, var: &impl Fn(&str) -> Option<String>) -> Result<Option<Target>, String> {
    let port_var = format!("{prefix}_TEST_PORT");
    let Some(raw_port) = var(&port_var) else {
        return Ok(None);
    };
    let port = raw_port
        .parse::<u16>()
        .map_err(|_| format!("{port_var}: {raw_port} is not a port"))?;
    let host_var = format!("{prefix}_TEST_HOST");
    let host = var(&host_var).unwrap_or_else(|| "127.0.0.1".to_owned());
    if let Err(why) = check_target(&host, port) {
        let culprit = if LOOPBACK.contains(&host.as_str()) {
            &port_var
        } else {
            &host_var
        };
        return Err(format!("{culprit}: {why}"));
    }
    let password_var = format!("{prefix}_TEST_PASSWORD");
    let password = var(&password_var).ok_or_else(|| format!("{password_var}: not set"))?;
    Ok(Some(Target {
        host,
        port,
        password,
    }))
}

/// The target of every engine, none of them connected to; the first refusal ends the lookup.
fn resolve_targets(
    var: &impl Fn(&str) -> Option<String>,
) -> Result<Vec<(Engine, Option<Target>)>, String> {
    Engine::ALL
        .into_iter()
        .map(|engine| Ok((engine, target(engine.prefix(), var)?)))
        .collect()
}

/// A small deterministic generator, so every run loads the same documents.
struct Lcg(u64);

impl Lcg {
    /// The next value below `bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

fn main() -> ExitCode {
    let targets = match resolve_targets(&|name| std::env::var(name).ok()) {
        Ok(targets) => targets,
        Err(why) => {
            eprintln!("refused: {why}");
            return ExitCode::from(2);
        }
    };
    let mut failed = false;
    for (engine, found) in targets {
        let prefix = engine.prefix();
        let Some(found) = found else {
            println!("{prefix}: skipped ({prefix}_TEST_PORT not set)");
            continue;
        };
        match engine.seed(&found) {
            Ok(counts) => println!("{prefix}: seeded, {counts}"),
            Err(why) => {
                eprintln!("{prefix}: failed: {why}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Runs the demo script on the SQL Server and counts what it made.
fn seed_sql(target: &Target) -> Result<String, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let mut config = Config::new();
        config.host(&target.host);
        config.port(target.port);
        config.authentication(AuthMethod::sql_server("sa", &target.password));
        config.trust_cert();
        config.encryption(EncryptionLevel::Required);
        let tcp = TcpStream::connect(config.get_addr())
            .await
            .map_err(|error| error.to_string())?;
        tcp.set_nodelay(true).map_err(|error| error.to_string())?;
        let mut client = Client::connect(config, tcp.compat_write())
            .await
            .map_err(|error| error.to_string())?;
        for batch in split_batches(DEMO_SQL) {
            client
                .simple_query(batch)
                .await
                .map_err(|error| error.to_string())?
                .into_results()
                .await
                .map_err(|error| error.to_string())?;
        }
        let row = client
            .simple_query(
                "SELECT (SELECT COUNT(*) FROM sales.customers), \
                 (SELECT COUNT(*) FROM sales.products), (SELECT COUNT(*) FROM sales.orders)",
            )
            .await
            .map_err(|error| error.to_string())?
            .into_row()
            .await
            .map_err(|error| error.to_string())?
            .ok_or("no count row")?;
        let count = |column: usize| -> Result<i32, String> {
            row.try_get::<i32, _>(column)
                .map_err(|error| error.to_string())?
                .ok_or_else(|| format!("column {column} is null"))
        };
        Ok(format!(
            "demo_shop: {} customers, {} products, {} orders",
            count(0)?,
            count(1)?,
            count(2)?
        ))
    })
}

/// One `SCAN` page of the `shop:*` keys: the next cursor and the keys found.
fn scan_shop(con: &mut redis::Connection, cursor: u64) -> Result<(u64, Vec<String>), String> {
    redis::cmd("SCAN")
        .arg(cursor)
        .arg("MATCH")
        .arg("shop:*")
        .arg("COUNT")
        .arg(1000)
        .query(con)
        .map_err(|error| error.to_string())
}

/// Replaces the `shop:*` keys on the Redis server.
fn seed_redis(target: &Target) -> Result<String, String> {
    let config = KvConfig {
        host: target.host.clone(),
        port: target.port,
        password: target.password.clone(),
        ..KvConfig::default()
    };
    let client = redis::Client::open(config.url()).map_err(|error| error.to_string())?;
    let mut con = client
        .get_connection_with_timeout(Duration::from_secs(10))
        .map_err(|error| error.to_string())?;
    let mut cursor = 0u64;
    loop {
        let (next, keys) = scan_shop(&mut con, cursor)?;
        if !keys.is_empty() {
            redis::cmd("UNLINK")
                .arg(&keys)
                .query::<i64>(&mut con)
                .map_err(|error| error.to_string())?;
        }
        cursor = next;
        if cursor == 0 {
            break;
        }
    }
    let mut pipe = redis::pipe();
    for id in 1..=50usize {
        pipe.cmd("HSET")
            .arg(format!("shop:customer:{id}"))
            .arg("name")
            .arg(format!("Klant {id}"))
            .arg("city")
            .arg(CITIES[id % CITIES.len()])
            .ignore();
    }
    pipe.cmd("RPUSH")
        .arg("shop:cart:7")
        .arg(&SKUS[..3])
        .ignore()
        .cmd("ZADD")
        .arg("shop:leaderboard")
        .arg(&[
            (980, "Klant 12"),
            (870, "Klant 7"),
            (755, "Klant 33"),
            (640, "Klant 2"),
            (512, "Klant 48"),
        ])
        .ignore()
        .cmd("SADD")
        .arg("shop:sessions")
        .arg(&["sess-a1f3", "sess-b2e4", "sess-c3d5"])
        .ignore()
        .cmd("SET")
        .arg("shop:config:feature:dark")
        .arg("on")
        .ignore();
    // A stream of order events, and one group reading it: the group holds one entry its reader has
    // not acknowledged, which is what its pill under the timeline shows.
    for (id, kind, order) in [
        ("1700000000100-1", "order.created", "ORD-1001"),
        ("1700000000200-1", "order.paid", "ORD-1002"),
        ("1700000000300-1", "order.shipped", "ORD-1003"),
    ] {
        pipe.cmd("XADD")
            .arg("shop:events")
            .arg(id)
            .arg("type")
            .arg(kind)
            .arg("order")
            .arg(order)
            .ignore();
    }
    pipe.cmd("XGROUP")
        .arg("CREATE")
        .arg("shop:events")
        .arg("billing")
        .arg("0")
        .ignore()
        .cmd("XREADGROUP")
        .arg("GROUP")
        .arg("billing")
        .arg("worker-1")
        .arg("COUNT")
        .arg("1")
        .arg("STREAMS")
        .arg("shop:events")
        .arg(">")
        .ignore();
    pipe.query::<()>(&mut con)
        .map_err(|error| error.to_string())?;
    let mut total = 0;
    let mut cursor = 0u64;
    loop {
        let (next, keys) = scan_shop(&mut con, cursor)?;
        total += keys.len();
        cursor = next;
        if cursor == 0 {
            break;
        }
    }
    Ok(format!("{total} shop:* keys"))
}

/// `Basic` credentials for user `elastic`.
fn basic_auth(password: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::from("Basic ");
    for chunk in format!("elastic:{password}").as_bytes().chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, byte)| {
            acc | u32::from(*byte) << (16 - 8 * i)
        });
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The requests the seeder sends to Elasticsearch.
#[derive(Clone, Copy, Debug)]
enum Method {
    Delete,
    Put,
    Post,
}

/// The URL of `path` on the Elasticsearch server; an IPv6 host keeps its colons inside brackets.
fn es_url(target: &Target, path: &str) -> String {
    let host = &target.host;
    if host.contains(':') {
        format!("http://[{host}]:{}{path}", target.port)
    } else {
        format!("http://{host}:{}{path}", target.port)
    }
}

/// One request to Elasticsearch; a status of 400 or more is an error carrying the body.
fn es_call(
    agent: &ureq::Agent,
    target: &Target,
    method: Method,
    path: &str,
    body: Option<String>,
) -> Result<Value, String> {
    let url = es_url(target, path);
    let auth = basic_auth(&target.password);
    let body = body.unwrap_or_default();
    let sent = match method {
        Method::Delete => agent.delete(&url).header("Authorization", &auth).call(),
        Method::Put => agent
            .put(&url)
            .header("Authorization", &auth)
            .content_type("application/json")
            .send(body),
        Method::Post => agent
            .post(&url)
            .header("Authorization", &auth)
            .content_type("application/x-ndjson")
            .send(body),
    };
    let mut response = sent.map_err(|error| error.to_string())?;
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|error| error.to_string())?;
    if status >= 400 {
        return Err(format!("{method:?} {path}: {status} {text}"));
    }
    Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
}

/// Sends `docs` to `index` in `_bulk` chunks; the index is refreshed after each chunk.
fn es_bulk(
    agent: &ureq::Agent,
    target: &Target,
    index: &str,
    docs: &[Value],
) -> Result<(), String> {
    for chunk in docs.chunks(BULK_CHUNK) {
        let mut body = String::new();
        for doc in chunk {
            body.push_str("{\"index\":{}}\n");
            body.push_str(&doc.to_string());
            body.push('\n');
        }
        let reply = es_call(
            agent,
            target,
            Method::Post,
            &format!("/{index}/_bulk?refresh=true"),
            Some(body),
        )?;
        if reply["errors"].as_bool().unwrap_or(false) {
            return Err(format!("bulk into {index} reported errors"));
        }
    }
    Ok(())
}

/// The first day of the demo data.
fn epoch() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap_or(NaiveDate::MIN)
        .and_time(NaiveTime::MIN)
}

/// An Elasticsearch `date` value.
fn iso(moment: NaiveDateTime) -> String {
    moment.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// The documents of `shop-customers`: the same ones on every call.
fn customer_docs() -> Vec<Value> {
    let mut lcg = Lcg(42);
    (1..=CUSTOMERS)
        .map(|id| {
            let since = epoch() - Span::days(lcg.below(1500) as i64);
            json!({
                "name": format!("Klant {id}"),
                "city": CITIES[id % CITIES.len()],
                "vip": lcg.below(10) == 0,
                "since": iso(since),
            })
        })
        .collect()
}

/// The documents of `shop-orders-2026`: the same ones on every call.
fn order_docs() -> Vec<Value> {
    let mut lcg = Lcg(43);
    (0..ES_ORDERS)
        .map(|_| {
            let created = epoch() + Span::minutes(lcg.below(10 * 30 * 24 * 60) as i64);
            let lines: Vec<Value> = (0..=lcg.below(3))
                .map(|_| {
                    let sku = SKUS[lcg.below(SKUS.len() as u64) as usize];
                    json!({"sku": sku, "qty": 1 + lcg.below(3)})
                })
                .collect();
            json!({
                "customer_id": 1 + lcg.below(CUSTOMERS as u64),
                "total": lcg.below(150_000) as f64 / 100.0,
                "status": STATUSES[lcg.below(STATUSES.len() as u64) as usize],
                "created": iso(created),
                "lines": lines,
            })
        })
        .collect()
}

/// Replaces the `shop-*` indices on the Elasticsearch server.
fn seed_es(target: &Target) -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(120)))
        .build()
        .into();
    es_call(
        &agent,
        target,
        Method::Delete,
        "/shop-customers,shop-orders-2026?ignore_unavailable=true",
        None,
    )?;
    let settings = json!({"number_of_shards": 1, "number_of_replicas": 0});
    let customers = json!({
        "settings": settings,
        "mappings": {"properties": {
            "name": {"type": "text"},
            "city": {"type": "keyword"},
            "vip": {"type": "boolean"},
            "since": {"type": "date"},
        }},
    });
    let orders = json!({
        "settings": settings,
        "aliases": {"shop-orders": {}},
        "mappings": {"properties": {
            "customer_id": {"type": "integer"},
            "total": {"type": "double"},
            "status": {"type": "keyword"},
            "created": {"type": "date"},
            "lines": {"type": "nested", "properties": {
                "sku": {"type": "keyword"},
                "qty": {"type": "integer"},
            }},
        }},
    });
    es_call(
        &agent,
        target,
        Method::Put,
        "/shop-customers",
        Some(customers.to_string()),
    )?;
    es_call(
        &agent,
        target,
        Method::Put,
        "/shop-orders-2026",
        Some(orders.to_string()),
    )?;
    es_bulk(&agent, target, "shop-customers", &customer_docs())?;
    es_bulk(&agent, target, "shop-orders-2026", &order_docs())?;
    let count = |index: &str| -> Result<u64, String> {
        let reply = es_call(
            &agent,
            target,
            Method::Post,
            &format!("/{index}/_count"),
            None,
        )?;
        reply["count"].as_u64().ok_or_else(|| "no count".to_owned())
    };
    Ok(format!(
        "shop-customers {}, shop-orders {}",
        count("shop-customers")?,
        count("shop-orders")?
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An environment lookup over `pairs`.
    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    // The tunnel port must be refused whatever loopback name is used, and the message must say why.
    #[test]
    fn check_target_refuses_the_tunnel_port_on_every_loopback_host() {
        for host in LOOPBACK {
            let why = check_target(host, 1433).expect_err("port 1433 must be refused");
            assert!(why.contains("1433"), "{why}");
        }
    }

    // A remote host must be refused even on a harmless port; loopback names must pass.
    #[test]
    fn check_target_accepts_only_loopback_hosts() {
        assert!(check_target("example.test", 14330).is_err());
        for host in LOOPBACK {
            assert_eq!(check_target(host, 14330), Ok(()));
        }
    }

    // The refusal must name the variable that is wrong, port or host, or the user edits the wrong one.
    #[test]
    fn target_names_the_variable_that_was_refused() {
        let port = env(&[
            ("MSSQL_TEST_PORT", "1433"),
            ("MSSQL_TEST_PASSWORD", "secret"),
        ]);
        let why = target("MSSQL", &port).err().unwrap_or_default();
        assert!(why.starts_with("MSSQL_TEST_PORT:"), "{why}");
        let host = env(&[
            ("ES_TEST_HOST", "example.test"),
            ("ES_TEST_PORT", "19200"),
            ("ES_TEST_PASSWORD", "secret"),
        ]);
        let why = target("ES", &host).err().unwrap_or_default();
        assert!(why.starts_with("ES_TEST_HOST:"), "{why}");
    }

    // An unset port means "skip", a bad port or a missing password means "refuse".
    #[test]
    fn target_skips_without_a_port_and_refuses_unusable_values() {
        assert!(matches!(target("REDIS", &env(&[])), Ok(None)));
        let bad_port = env(&[("REDIS_TEST_PORT", "many")]);
        assert!(target("REDIS", &bad_port).is_err());
        let no_password = env(&[("REDIS_TEST_PORT", "16379")]);
        let why = target("REDIS", &no_password).err().unwrap_or_default();
        assert!(why.starts_with("REDIS_TEST_PASSWORD:"), "{why}");
    }

    // One refused engine must fail the whole lookup, so nothing is seeded before the refusal.
    #[test]
    fn resolve_targets_refuses_before_any_engine_is_used() {
        let vars = env(&[
            ("MSSQL_TEST_PORT", "14330"),
            ("MSSQL_TEST_PASSWORD", "secret"),
            ("ES_TEST_HOST", "example.test"),
            ("ES_TEST_PORT", "19200"),
            ("ES_TEST_PASSWORD", "secret"),
        ]);
        let why = resolve_targets(&vars).err().unwrap_or_default();
        assert!(why.starts_with("ES_TEST_HOST:"), "{why}");
    }

    // An IPv6 loopback host is allowed, so the URL must bracket it.
    #[test]
    fn es_url_brackets_an_ipv6_host() {
        let target = Target {
            host: "::1".to_owned(),
            port: 19200,
            password: "secret".to_owned(),
        };
        assert_eq!(es_url(&target, "/x"), "http://[::1]:19200/x");
    }

    // The UAT scenarios rely on these counts and on the same data every run.
    #[test]
    fn elasticsearch_documents_are_deterministic_and_complete() {
        let customers = customer_docs();
        let orders = order_docs();
        assert_eq!(customers.len(), CUSTOMERS);
        assert_eq!(orders.len(), ES_ORDERS);
        assert_eq!(customers, customer_docs());
        assert_eq!(orders, order_docs());
        for order in &orders {
            let status = order["status"].as_str().unwrap_or_default();
            assert!(STATUSES.contains(&status), "{order}");
            let lines = order["lines"].as_array().map_or(0, Vec::len);
            assert!((1..=3).contains(&lines), "{order}");
            assert!(order["lines"][0]["sku"].is_string(), "{order}");
            assert!(order["lines"][0]["qty"].is_u64(), "{order}");
        }
    }

    // The SQL script must split into its batches; a broken `GO` line shows up as another count.
    #[test]
    fn demo_script_splits_into_its_batches() {
        assert_eq!(split_batches(DEMO_SQL).len(), 9);
    }
}
