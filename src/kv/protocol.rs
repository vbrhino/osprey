//! Commands sent to the Redis thread and the settings one Redis profile carries.

use std::fmt::Write as _;
use std::time::Instant;

use crate::conn::config::ConnConfig;

/// The highest database index a Redis server has by default.
const LAST_DB: i64 = 15;

/// Everything needed to reach one Redis database.
/// `Debug` is hand-written: a derived one would print the password.
#[derive(Clone, PartialEq, Default)]
pub struct KvConfig {
    /// Host name or address of the server.
    pub host: String,
    /// TCP port to connect to.
    pub port: u16,
    /// ACL user name; empty for the default user.
    pub user: String,
    /// Password of `user`.
    pub password: String,
    /// Database index to open the session in.
    pub db: i64,
    /// Encrypt the connection with TLS.
    pub tls: bool,
    /// Accept the server certificate without validating it.
    pub insecure: bool,
    /// Refuse anything that would change data; enforced on the Redis thread.
    pub read_only: bool,
}

impl std::fmt::Debug for KvConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KvConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .field(
                "password",
                &if self.password.is_empty() { "" } else { "***" },
            )
            .field("db", &self.db)
            .field("tls", &self.tls)
            .field("insecure", &self.insecure)
            .field("read_only", &self.read_only)
            .finish()
    }
}

impl KvConfig {
    /// The Redis settings of a profile: its database field holds the index, empty for 0.
    pub fn from_conn(cfg: &ConnConfig) -> Result<Self, String> {
        let db = match cfg.database.as_deref().map(str::trim) {
            None | Some("") => 0,
            Some(text) => match text.parse::<i64>() {
                Ok(db @ 0..=LAST_DB) => db,
                _ => {
                    return Err(format!(
                        "database must be a number from 0 to {LAST_DB}, not {text}"
                    ));
                }
            },
        };
        Ok(Self {
            host: cfg.host.clone(),
            port: cfg.port,
            user: cfg.user.clone(),
            password: cfg.password.clone(),
            db,
            tls: cfg.encrypt,
            insecure: cfg.trust_cert,
            read_only: cfg.read_only,
        })
    }

    /// The URL the Redis client opens this connection with: `rediss://` for TLS, `#insecure` for a
    /// certificate taken as it comes, the database index as the path.
    pub fn url(&self) -> String {
        let mut url = String::from(if self.tls { "rediss://" } else { "redis://" });
        if !self.user.is_empty() || !self.password.is_empty() {
            let _ = write!(
                url,
                "{}:{}@",
                percent_encode(&self.user),
                percent_encode(&self.password)
            );
        }
        // An IPv6 address keeps its colons only inside brackets; without them the port is read as
        // part of the address.
        let bracketed = self.host.contains(':');
        if bracketed {
            url.push('[');
        }
        url.push_str(&self.host);
        if bracketed {
            url.push(']');
        }
        let _ = write!(url, ":{}/{}", self.port, self.db);
        if self.insecure {
            url.push_str("#insecure");
        }
        url
    }
}

/// Where a paged read of one key's value starts.
#[derive(Clone, Debug, PartialEq)]
pub enum KeyCursor {
    /// The first page of the value.
    Start,
    /// The cursor a `HSCAN` or `SSCAN` reply came back with.
    Scan(u64),
    /// The index the next `LRANGE` or `ZRANGE` window starts at.
    Index(u64),
    /// The id of the oldest stream entry shown; the next page starts below it.
    Stream(String),
}

/// What the server says about a key above its value: how much it holds, how long it lives, what
/// it weighs and how it is stored.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyHeader {
    /// The key the header is about, as the key tree shows it.
    pub key: String,
    /// The type the server reported for the key; empty when nothing reported one.
    pub kind: String,
    /// Entries the key holds, or the bytes of its value for a string; None when the type has no
    /// count to give or the login may not ask.
    pub length: Option<u64>,
    /// How long the key has left.
    pub ttl: Ttl,
    /// Bytes the key weighs per `MEMORY USAGE`; None when the login may not ask.
    pub memory: Option<u64>,
    /// The `OBJECT ENCODING` the server reports; None when the login may not ask.
    pub encoding: Option<String>,
    /// The consumer groups of a stream, read with the header; empty for another type and for a
    /// stream no group reads yet.
    pub groups: Vec<StreamGroup>,
    /// The moment the header was read: the TTL countdown runs from here.
    pub read_at: Instant,
}

/// A consumer group of a stream and how far its readers keep up, as `XINFO GROUPS` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamGroup {
    /// The name the group reads the stream under.
    pub name: String,
    /// Entries delivered to its consumers and not acknowledged yet.
    pub pending: u64,
    /// Consumers that have read from the group.
    pub consumers: u64,
    /// Entries no consumer has read yet, a figure Redis 7 adds; None on an older server.
    pub lag: Option<u64>,
}

/// A consumer of a stream group, as `XINFO CONSUMERS` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamConsumer {
    /// The name this consumer reads the stream under.
    pub name: String,
    /// Entries it holds and has not acknowledged.
    pub pending: u64,
    /// Milliseconds since it last read.
    pub idle_ms: u64,
}

/// How long a key has left, as the `PTTL` reply says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ttl {
    /// Milliseconds the key had left when the header was read.
    Left(u64),
    /// The key has no expiry.
    Never,
    /// `PTTL` was refused, or the key is gone: the header has no TTL to show.
    Unknown,
}

/// A request for the Redis thread. Not `Debug`: a derived `Debug` would print the password.
pub enum KvCommand {
    /// Open a connection with these settings.
    Connect(KvConfig),
    /// Read one page of the value of `key` as a result set under `query_id`, bounded by the
    /// worker's own page size.
    ReadKey {
        /// Identifies this read so the UI can ignore events of older ones.
        query_id: u64,
        /// The key as the key tree shows it: bytes written by `escape_bytes`.
        key: String,
        /// The type the server reported for the key.
        kind: String,
        /// Where this page starts.
        from: KeyCursor,
        /// Entries the scan of this key must match, as Redis reads a `MATCH`; empty reads every
        /// entry, and a type read in a window has nothing to match against.
        filter: String,
    },
    /// Ask for the hashes `keys` as one table under `query_id`: one row per key, its fields as
    /// columns. The Redis thread reads at most [`crate::kv::reply::FOLDER_KEYS`] of them.
    FolderTable {
        /// Identifies this read so the UI can ignore events of older ones.
        query_id: u64,
        /// The keys of one folder of the key tree, as the tree shows them: bytes written by
        /// `escape_bytes`.
        keys: Vec<String>,
    },
    /// Run `script` as one query, one command per non-empty line, reported under `query_id`.
    Execute {
        /// Identifies this query so the UI can ignore events of older ones.
        query_id: u64,
        /// The script to run; the Redis thread splits it into lines.
        script: String,
        /// Single-use read-only override: this one command skips the gate.
        allow_write: bool,
    },
    /// Ask for the consumers of one group of a stream key, answered under `request_id`.
    KeyConsumers {
        /// Identifies this request so the UI can match its answer to the group that asked.
        request_id: u64,
        /// The key as the key tree shows it: bytes written by `escape_bytes`.
        key: String,
        /// The group whose readers are asked for.
        group: String,
    },
    /// Ask for the keys under one prefix of the key tree, answered under `request_id`.
    Scan {
        /// Identifies this request so the UI can match its answer to the folder it asked for.
        request_id: u64,
        /// The folder whose keys to list, as the tree shows it.
        prefix: String,
    },
    /// Sample up to `sample` keys with `SCAN` and report their memory as result sets under
    /// `query_id`; the cancel flag stops the scan.
    Analyse {
        /// Identifies this analysis so the UI can ignore events of older queries.
        query_id: u64,
        /// The most keys to sample.
        sample: usize,
    },
    /// Ask for the health of the server, answered with `Health` or `HealthFailed`.
    Health,
    /// Close the current connection.
    Disconnect,
    /// End the Redis thread.
    Shutdown,
}

/// A URL component as the Redis client reads it back: everything outside the unreserved set of
/// RFC 3986 as `%XX`, so a password with `@`, `:` or `%` in it stays one password.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::KvConfig;
    use crate::conn::config::ConnConfig;

    /// A profile's settings, with the database left to each test.
    fn conn(database: Option<&str>) -> ConnConfig {
        ConnConfig {
            host: "cache.example.test".to_owned(),
            port: 6380,
            database: database.map(str::to_owned),
            user: "sa".to_owned(),
            password: "secret".to_owned(),
            ..ConnConfig::default()
        }
    }

    // A profile without a database must land on 0, and one with an index out of the range Redis
    // has, or with anything but a number, must be refused instead of silently opening db 0.
    #[test]
    fn from_conn_reads_the_database_field_as_an_index() {
        for empty in [None, Some(""), Some("  ")] {
            assert_eq!(KvConfig::from_conn(&conn(empty)).unwrap().db, 0);
        }
        assert_eq!(KvConfig::from_conn(&conn(Some("7"))).unwrap().db, 7);
        assert_eq!(KvConfig::from_conn(&conn(Some("15"))).unwrap().db, 15);
        for bad in ["16", "-1", "0x1", "db0", "1.0"] {
            assert!(
                KvConfig::from_conn(&conn(Some(bad))).is_err(),
                "{bad} names no database"
            );
        }
    }

    // The rest of the profile has to carry over: a dropped encrypt or read_only would connect in
    // the clear, or let a read-only profile write.
    #[test]
    fn from_conn_carries_over_the_settings_that_are_not_the_database() {
        let cfg = KvConfig::from_conn(&ConnConfig {
            host: "cache.example.test".to_owned(),
            port: 6380,
            database: None,
            user: "sa".to_owned(),
            password: "secret".to_owned(),
            trust_cert: true,
            encrypt: true,
            read_only: true,
            ..ConnConfig::default()
        })
        .unwrap();
        assert_eq!(
            cfg,
            KvConfig {
                host: "cache.example.test".to_owned(),
                port: 6380,
                user: "sa".to_owned(),
                password: "secret".to_owned(),
                db: 0,
                tls: true,
                insecure: true,
                read_only: true,
            }
        );
    }

    // A password carrying @, : or % would otherwise end the userinfo early and address another
    // host, or turn part of itself into an escape the client decodes into something else.
    #[test]
    fn url_percent_encodes_user_and_password() {
        let cfg = KvConfig {
            host: "cache.example.test".to_owned(),
            port: 6380,
            user: "ad min".to_owned(),
            password: "p@ss:word/100%".to_owned(),
            db: 3,
            ..KvConfig::default()
        };
        assert_eq!(
            cfg.url(),
            "redis://ad%20min:p%40ss%3Aword%2F100%25@cache.example.test:6380/3"
        );
    }

    // No user and no password must leave no `@` behind, and an IPv6 host keeps its brackets or the
    // port is read as part of the address.
    #[test]
    fn url_omits_an_empty_login_and_brackets_an_ipv6_host() {
        let cfg = KvConfig {
            host: "::1".to_owned(),
            port: 6380,
            ..KvConfig::default()
        };
        assert_eq!(cfg.url(), "redis://[::1]:6380/0");
    }

    // TLS is the scheme, an unvalidated certificate is the fragment: a `#insecure` on a plain
    // connection is ignored by the client, so both have to follow the scheme.
    #[test]
    fn url_names_tls_in_the_scheme_and_insecurity_in_the_fragment() {
        let cfg = KvConfig {
            host: "cache.example.test".to_owned(),
            port: 6380,
            tls: true,
            insecure: true,
            ..KvConfig::default()
        };
        assert_eq!(cfg.url(), "rediss://cache.example.test:6380/0#insecure");
    }

    // A hand-written Debug can drop a field, print the password, or list fields in the wrong
    // order; the exact string pins the whole shape at once.
    #[test]
    fn debug_lists_every_field_in_declaration_order_with_the_password_redacted() {
        let cfg = KvConfig {
            host: "cache.example.test".to_owned(),
            port: 6380,
            user: "sa".to_owned(),
            password: "secret".to_owned(),
            db: 3,
            tls: true,
            insecure: true,
            read_only: true,
        };
        assert_eq!(
            format!("{cfg:?}"),
            r#"KvConfig { host: "cache.example.test", port: 6380, user: "sa", password: "***", db: 3, tls: true, insecure: true, read_only: true }"#
        );
    }

    // Redacting an empty password to "***" would hide that no password was given at all.
    #[test]
    fn debug_prints_an_empty_password_as_empty() {
        let cfg = KvConfig {
            password: String::new(),
            ..KvConfig::default()
        };
        assert!(format!("{cfg:?}").contains(r#"password: """#));
    }
}
