//! Commands sent to the Elasticsearch thread and the settings one Elasticsearch profile carries.

use crate::conn::config::ConnConfig;

/// Everything needed to reach one Elasticsearch cluster.
/// `Debug` is hand-written: a derived one would print the credentials in `auth`.
#[derive(Clone, PartialEq, Default)]
pub struct EsConfig {
    /// Scheme, host, port and optional path prefix every request path is appended to, without a trailing `/`.
    pub base_url: String,
    /// The full `Authorization` header value; `None` sends none.
    pub auth: Option<String>,
    /// Accept the server certificate without validating it.
    pub insecure: bool,
    /// Refuse anything that would change data; enforced on the Elasticsearch thread.
    pub read_only: bool,
    /// The index the profile names, shown in the bar; empty for none.
    pub default_index: String,
}

impl std::fmt::Debug for EsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EsConfig")
            .field("base_url", &self.base_url)
            .field("auth", &self.auth.as_ref().map(|_| "***"))
            .field("insecure", &self.insecure)
            .field("read_only", &self.read_only)
            .field("default_index", &self.default_index)
            .finish()
    }
}

impl EsConfig {
    /// The Elasticsearch settings of a profile: a host that is a full `http(s)://` URL wins over port and
    /// `encrypt`; a user means basic auth, a password without a user an API key.
    pub fn from_conn(cfg: &ConnConfig) -> Self {
        let host = cfg.host.trim();
        let lower = host.to_ascii_lowercase();
        let base_url = if lower.starts_with("http://") || lower.starts_with("https://") {
            without_userinfo(host.trim_end_matches('/'))
        } else {
            let scheme = if cfg.encrypt { "https" } else { "http" };
            // An IPv6 address keeps its colons only inside brackets.
            if host.contains(':') {
                format!("{scheme}://[{host}]:{}", cfg.port)
            } else {
                format!("{scheme}://{host}:{}", cfg.port)
            }
        };
        let auth = if !cfg.user.is_empty() {
            Some(format!(
                "Basic {}",
                base64(format!("{}:{}", cfg.user, cfg.password).as_bytes())
            ))
        } else if !cfg.password.is_empty() {
            Some(format!("ApiKey {}", cfg.password))
        } else {
            None
        };
        Self {
            base_url,
            auth,
            insecure: cfg.trust_cert,
            read_only: cfg.read_only,
            default_index: cfg
                .database
                .as_deref()
                .map(str::trim)
                .unwrap_or_default()
                .to_owned(),
        }
    }
}

/// `url` without a `user:password@` in its authority, which would otherwise end up in the history key.
fn without_userinfo(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let end = rest.find('/').unwrap_or(rest.len());
    match rest[..end].rsplit_once('@') {
        Some((_, hostname)) => format!("{scheme}://{hostname}{}", &rest[end..]),
        None => url.to_owned(),
    }
}

/// A request for the Elasticsearch thread. Not `Debug`: a derived `Debug` would print the credentials.
pub enum EsCommand {
    /// Reach the cluster with these settings.
    Connect(EsConfig),
    /// Run `script` as one query, one console request after the other, reported under `query_id`.
    Execute {
        /// Identifies this query so the UI can ignore events of older ones.
        query_id: u64,
        /// Dev Tools console text; the Elasticsearch thread parses it into requests.
        script: String,
        /// Single-use read-only override: this one command skips the gate.
        allow_write: bool,
    },
    /// Ask for the indices and aliases of the cluster, answered under `request_id`.
    ListIndices {
        /// Identifies this request so the UI can match its answer.
        request_id: u64,
    },
    /// Ask for the fields of one index or alias, answered under `request_id`.
    ListFields {
        /// Identifies this request so the UI can match its answer to the index it asked for.
        request_id: u64,
        /// The index or alias whose fields to list.
        index: String,
    },
    /// Ask for the details of one index or alias, answered as the result sets of query `query_id`.
    IndexDetails {
        /// Identifies this query so the UI can match its sets.
        query_id: u64,
        /// The index or alias to describe.
        index: String,
    },
    /// Ask for the health of the cluster, answered with `Health` or `HealthFailed`.
    Health,
    /// Forget the cluster.
    Disconnect,
    /// End the Elasticsearch thread.
    Shutdown,
}

/// `bytes` in standard base64 with padding, as basic auth carries user and password.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::EsConfig;
    use crate::conn::config::ConnConfig;

    /// A profile without credentials, on the given host.
    fn conn(host: &str) -> ConnConfig {
        ConnConfig {
            host: host.to_owned(),
            port: 9201,
            ..ConnConfig::default()
        }
    }

    // A bare host has to get the scheme `encrypt` asks for and the profile's port, or the client talks
    // plain HTTP to a TLS port, or the default port of another cluster.
    #[test]
    fn a_bare_host_gets_scheme_and_port() {
        assert_eq!(
            EsConfig::from_conn(&conn("search.example.test")).base_url,
            "http://search.example.test:9201"
        );
        let tls = ConnConfig {
            encrypt: true,
            ..conn("search.example.test")
        };
        assert_eq!(
            EsConfig::from_conn(&tls).base_url,
            "https://search.example.test:9201"
        );
        assert_eq!(
            EsConfig::from_conn(&conn("::1")).base_url,
            "http://[::1]:9201"
        );
    }

    // A full URL is what the user pasted, prefix and all: adding the port or swapping the scheme would
    // address another server, and a trailing `/` would double up with the request path's.
    #[test]
    fn a_url_host_is_the_base_url_as_given() {
        let cfg = ConnConfig {
            encrypt: false,
            ..conn("https://search.example.test/es/")
        };
        assert_eq!(
            EsConfig::from_conn(&cfg).base_url,
            "https://search.example.test/es"
        );
    }

    // The base url is the history key's server_name: a profile stored with `u:p@` in its host leaks the password there.
    #[test]
    fn userinfo_in_a_url_host_never_reaches_the_base_url() {
        let cfg = conn("http://u:p@example.test:9200/es/");
        assert_eq!(
            EsConfig::from_conn(&cfg).base_url,
            "http://example.test:9200/es"
        );
        // `@` in the password is all userinfo; `@` in the path is not.
        assert_eq!(
            EsConfig::from_conn(&conn("http://u:p@ss@example.test:9200")).base_url,
            "http://example.test:9200"
        );
        assert_eq!(
            EsConfig::from_conn(&conn("http://example.test:9200/a@b")).base_url,
            "http://example.test:9200/a@b"
        );
    }

    // The three ways to authenticate: a wrong pick sends a password as an API key, or nothing at all.
    #[test]
    fn credentials_become_basic_api_key_or_nothing() {
        let basic = ConnConfig {
            user: "sa".to_owned(),
            password: "secret".to_owned(),
            ..conn("search.example.test")
        };
        assert_eq!(
            EsConfig::from_conn(&basic).auth.as_deref(),
            Some("Basic c2E6c2VjcmV0")
        );
        let api_key = ConnConfig {
            password: "secret".to_owned(),
            ..conn("search.example.test")
        };
        assert_eq!(
            EsConfig::from_conn(&api_key).auth.as_deref(),
            Some("ApiKey secret")
        );
        assert_eq!(EsConfig::from_conn(&conn("search.example.test")).auth, None);
    }

    // Base64 pads a last group of one or two bytes; a wrong pad is a login the server refuses.
    #[test]
    fn basic_auth_pads_every_length() {
        for (user, encoded) in [("a", "YTpz"), ("ab", "YWI6cw=="), ("abc", "YWJjOnM=")] {
            let cfg = ConnConfig {
                user: user.to_owned(),
                password: "s".to_owned(),
                ..conn("search.example.test")
            };
            assert_eq!(
                EsConfig::from_conn(&cfg).auth,
                Some(format!("Basic {encoded}"))
            );
        }
    }

    // A dropped trust_cert, read_only or database would reject a self-signed cluster, let a read-only
    // profile write, or lose the index the bar shows.
    #[test]
    fn from_conn_carries_over_the_other_settings() {
        let cfg = EsConfig::from_conn(&ConnConfig {
            database: Some(" orders ".to_owned()),
            trust_cert: true,
            read_only: true,
            ..conn("search.example.test")
        });
        assert!(cfg.insecure);
        assert!(cfg.read_only);
        assert_eq!(cfg.default_index, "orders");
    }

    // The credentials must never reach a log line or a panic message.
    #[test]
    fn debug_prints_auth_as_stars() {
        let cfg = EsConfig {
            base_url: "http://search.example.test:9201".to_owned(),
            auth: Some("ApiKey secret".to_owned()),
            ..EsConfig::default()
        };
        assert_eq!(
            format!("{cfg:?}"),
            r#"EsConfig { base_url: "http://search.example.test:9201", auth: Some("***"), insecure: false, read_only: false, default_index: "" }"#
        );
    }
}
