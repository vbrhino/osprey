//! Loads the business demo data (`demo_shop`) into the local test servers named by the environment.
//!
//! An engine is seeded when its `<ENGINE>_TEST_PORT` is set; the others are reported as skipped.
//! Variables per engine (`MSSQL`, `REDIS`, `ES`): `_TEST_HOST` (default `127.0.0.1`),
//! `_TEST_PORT`, `_TEST_PASSWORD`. Every target is checked before anything is connected to.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Duration;

use chrono::{Duration as Span, NaiveDate};
use mssql_ui::kv::protocol::KvConfig;
use mssql_ui::sql::batch::split_batches;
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

/// Where one engine is and how to log in; `None` for the engine when its port is not set.
struct Target {
    host: String,
    port: u16,
    password: String,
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

/// The target of `prefix` (`MSSQL`, `REDIS`, `ES`) from the environment: `Ok(None)` when its port is
/// not set, `Err` naming the variable when a value is unusable.
fn target(prefix: &str) -> Result<Option<Target>, String> {
    let port_var = format!("{prefix}_TEST_PORT");
    let Ok(raw_port) = std::env::var(&port_var) else {
        return Ok(None);
    };
    let port = raw_port
        .parse::<u16>()
        .map_err(|_| format!("{port_var}: {raw_port} is not a port"))?;
    let host_var = format!("{prefix}_TEST_HOST");
    let host = std::env::var(&host_var).unwrap_or_else(|_| "127.0.0.1".to_owned());
    check_target(&host, port).map_err(|why| {
        let var = if LOOPBACK.contains(&host.as_str()) {
            &port_var
        } else {
            &host_var
        };
        format!("{var}: {why}")
    })?;
    let password_var = format!("{prefix}_TEST_PASSWORD");
    let password = std::env::var(&password_var).map_err(|_| format!("{password_var}: not set"))?;
    Ok(Some(Target {
        host,
        port,
        password,
    }))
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
    let mut targets = Vec::new();
    for prefix in ["MSSQL", "REDIS", "ES"] {
        match target(prefix) {
            Ok(found) => targets.push((prefix, found)),
            Err(why) => {
                eprintln!("refused: {why}");
                return ExitCode::from(2);
            }
        }
    }
    let mut failed = false;
    for (prefix, found) in targets {
        let Some(found) = found else {
            println!("{prefix}: skipped ({prefix}_TEST_PORT not set)");
            continue;
        };
        let outcome = match prefix {
            "MSSQL" => seed_sql(&found),
            "REDIS" => seed_redis(&found),
            _ => seed_es(&found),
        };
        match outcome {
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
        let count = |column: usize| row.get::<i32, _>(column).unwrap_or(-1);
        Ok(format!(
            "demo_shop: {} customers, {} products, {} orders",
            count(0),
            count(1),
            count(2)
        ))
    })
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
        let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg("shop:*")
            .arg("COUNT")
            .arg(1000)
            .query(&mut con)
            .map_err(|error| error.to_string())?;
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
    pipe.query::<()>(&mut con)
        .map_err(|error| error.to_string())?;
    let keys: Vec<String> = redis::cmd("KEYS")
        .arg("shop:*")
        .query(&mut con)
        .map_err(|error| error.to_string())?;
    Ok(format!("{} shop:* keys", keys.len()))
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

/// One request to Elasticsearch; a status of 400 or more is an error carrying the body.
fn es_call(
    agent: &ureq::Agent,
    target: &Target,
    method: &str,
    path: &str,
    body: Option<String>,
) -> Result<Value, String> {
    let url = format!("http://{}:{}{path}", target.host, target.port);
    let auth = basic_auth(&target.password);
    let sent = match (method, body) {
        ("DELETE", _) => agent.delete(&url).header("Authorization", &auth).call(),
        ("PUT", body) => agent
            .put(&url)
            .header("Authorization", &auth)
            .content_type("application/json")
            .send(body.unwrap_or_default()),
        (_, body) => agent
            .post(&url)
            .header("Authorization", &auth)
            .content_type("application/x-ndjson")
            .send(body.unwrap_or_default()),
    };
    let mut response = sent.map_err(|error| error.to_string())?;
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|error| error.to_string())?;
    if status >= 400 {
        return Err(format!("{method} {path}: {status} {text}"));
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
            let _ = writeln!(body, "{{\"index\":{{}}}}\n{doc}");
        }
        let reply = es_call(
            agent,
            target,
            "POST",
            &format!("/{index}/_bulk?refresh=true"),
            Some(body),
        )?;
        if reply["errors"].as_bool().unwrap_or(false) {
            return Err(format!("bulk into {index} reported errors"));
        }
    }
    Ok(())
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
        "DELETE",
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
        "PUT",
        "/shop-customers",
        Some(customers.to_string()),
    )?;
    es_call(
        &agent,
        target,
        "PUT",
        "/shop-orders-2026",
        Some(orders.to_string()),
    )?;
    let epoch = NaiveDate::from_ymd_opt(2026, 1, 1)
        .and_then(|day| day.and_hms_opt(0, 0, 0))
        .ok_or("bad epoch")?;
    let mut lcg = Lcg(42);
    let customer_docs: Vec<Value> = (1..=CUSTOMERS)
        .map(|id| {
            let since = epoch - Span::days(lcg.below(1500) as i64);
            json!({
                "name": format!("Klant {id}"),
                "city": CITIES[id % CITIES.len()],
                "vip": lcg.below(10) == 0,
                "since": since.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            })
        })
        .collect();
    let order_docs: Vec<Value> = (0..ES_ORDERS)
        .map(|_| {
            let created = epoch + Span::minutes(lcg.below(10 * 30 * 24 * 60) as i64);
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
                "created": created.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
                "lines": lines,
            })
        })
        .collect();
    es_bulk(&agent, target, "shop-customers", &customer_docs)?;
    es_bulk(&agent, target, "shop-orders-2026", &order_docs)?;
    let count = |index: &str| -> Result<u64, String> {
        let reply = es_call(&agent, target, "POST", &format!("/{index}/_count"), None)?;
        reply["count"].as_u64().ok_or("no count".to_owned())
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

    // The tunnel to a real server must be refused by port, whatever the host.
    #[test]
    fn check_target_refuses_the_tunnel_port() {
        assert!(check_target("127.0.0.1", 1433).is_err());
    }

    // A remote host must be refused even on a harmless port; loopback names must pass.
    #[test]
    fn check_target_accepts_only_loopback_hosts() {
        assert!(check_target("example.test", 14330).is_err());
        for host in LOOPBACK {
            assert_eq!(check_target(host, 14330), Ok(()));
        }
    }
}
