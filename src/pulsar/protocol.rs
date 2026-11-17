//! Commands sent to the Pulsar thread and the settings one Pulsar profile carries.

use crate::conn::config::ConnConfig;
use crate::pulsar::messages::Ask;
use crate::pulsar::tree::TopicNode;
use crate::store::profiles::Auth;

/// The audience a Pulsar token is minted for when the profile names none.
const DEFAULT_AUDIENCE: &str = "pulsar";

/// The HTTP method a Pulsar request asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Post,
    Put,
    Delete,
}

impl Method {
    /// The method as a request line writes it.
    pub fn name(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Head => "HEAD",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
        }
    }

    /// The method a request line word names, in any case; None for a word that is not a method.
    pub fn parse(word: &str) -> Option<Self> {
        match word.to_ascii_uppercase().as_str() {
            "GET" => Some(Method::Get),
            "HEAD" => Some(Method::Head),
            "POST" => Some(Method::Post),
            "PUT" => Some(Method::Put),
            "DELETE" => Some(Method::Delete),
            _ => None,
        }
    }
}

/// One request to a broker's admin REST: its method and its path starting with `/`, the query
/// string kept on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PulsarRequest {
    /// The method the request asks for.
    pub method: Method,
    /// The path, with the query string appended when the request carries one.
    pub path: String,
}

/// Everything needed to reach one Pulsar broker's admin REST API.
/// `Debug` is hand-written: a derived one would print the client secret.
#[derive(Clone, PartialEq, Default)]
pub struct PulsarConfig {
    /// Scheme, host, port and optional path prefix every request path is appended to, without a trailing `/`.
    pub base_url: String,
    /// The tenant the profile browses; empty for every tenant the broker lists.
    pub tenant: String,
    /// The namespace the profile browses; empty for every namespace of its tenant.
    pub namespace: String,
    /// The OAuth2 issuer a service account mints its token at; empty mints none.
    pub issuer_url: String,
    /// The OAuth2 client id, sent to the issuer as basic auth's user.
    pub client_id: String,
    /// The OAuth2 client secret, sent to the issuer as basic auth's password.
    pub client_secret: String,
    /// The audience the token is minted for; `pulsar` when the profile names none.
    pub audience: String,
    /// Accept the server certificate without validating it.
    pub insecure: bool,
}

impl std::fmt::Debug for PulsarConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PulsarConfig")
            .field("base_url", &self.base_url)
            .field("tenant", &self.tenant)
            .field("namespace", &self.namespace)
            .field("issuer_url", &self.issuer_url)
            .field("client_id", &self.client_id)
            .field(
                "client_secret",
                &if self.client_secret.is_empty() {
                    ""
                } else {
                    "***"
                },
            )
            .field("audience", &self.audience)
            .field("insecure", &self.insecure)
            .finish()
    }
}

impl PulsarConfig {
    /// The Pulsar settings of a profile: a host that is a full `http(s)://` URL wins over port and
    /// `encrypt`; the user and password of a service-account profile are its client id and secret.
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
        let text = |value: &Option<String>| value.as_deref().unwrap_or_default().trim().to_owned();
        let audience = text(&cfg.audience);
        // Authentication None is a broker that wants no token: an issuer left in the row from an
        // earlier choice would have the thread mint one and send it anyway.
        let account = cfg.auth != Auth::None;
        Self {
            base_url,
            tenant: text(&cfg.tenant),
            namespace: text(&cfg.namespace),
            issuer_url: if account {
                text(&cfg.issuer_url)
            } else {
                String::new()
            },
            client_id: if account {
                cfg.user.trim().to_owned()
            } else {
                String::new()
            },
            client_secret: if account {
                cfg.password.clone()
            } else {
                String::new()
            },
            audience: if audience.is_empty() {
                DEFAULT_AUDIENCE.to_owned()
            } else {
                audience
            },
            insecure: cfg.trust_cert,
        }
    }

    /// Whether this profile authenticates as a service account: an issuer to mint at, an id and a secret.
    pub fn service_account(&self) -> bool {
        !self.issuer_url.is_empty()
    }

    /// The tenant and namespace the profile browses, as the broker names them: `tenant/namespace`,
    /// `tenant` for a whole tenant, empty for everything it lists.
    pub fn scope(&self) -> String {
        match (self.tenant.is_empty(), self.namespace.is_empty()) {
            (true, _) => String::new(),
            (false, true) => self.tenant.clone(),
            (false, false) => format!("{}/{}", self.tenant, self.namespace),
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

/// A request for the Pulsar thread. Not `Debug`: a derived `Debug` would print the client secret.
pub enum PulsarCommand {
    /// Reach the broker with these settings.
    Connect(PulsarConfig),
    /// Run `script` as one query, its requests one after the other, reported under `query_id`.
    Execute {
        /// Identifies this query so the UI can ignore events of older ones.
        query_id: u64,
        /// Console text: one `METHOD path` per line; the Pulsar thread parses it into requests.
        script: String,
    },
    /// Ask for one node of the topic tree, answered under `request_id`.
    List {
        /// Identifies this request so the UI can match its answer.
        request_id: u64,
        /// The node whose children to list.
        node: TopicNode,
    },
    /// Ask for the figures of one topic's page, answered under `query_id`: the one stats request
    /// whose answer the broker already sums over the topic's partitions.
    Stats {
        /// Identifies this read so the UI can match its answer.
        query_id: u64,
        /// The topic as the admin API names it in a path: `tenant/namespace/name`.
        topic: String,
        /// Whether the topic is split over partitions, which is what picks the request.
        partitioned: bool,
    },
    /// Walk the messages of one topic's page, answered one message at a time under `query_id`:
    /// a broker hands out one message per request, so the walk is `count` of them and each answer
    /// comes back while the ones behind it are still being read.
    Messages {
        /// Identifies this read so the UI can match its answers.
        query_id: u64,
        /// The topic as the admin API names it in a path: `tenant/namespace/name`.
        topic: String,
        /// Whether the topic is split over partitions, which is what picks the names walked.
        partitioned: bool,
        /// Where the walk starts and how many messages it asks for.
        ask: Ask,
    },
    /// Ask for the schema of one topic, answered under its topic: the broker holds one definition
    /// per topic, so a connection asks for it once.
    Schema {
        /// The topic as the admin API names it in a path: `tenant/namespace/name`.
        topic: String,
    },
    /// Forget the broker.
    Disconnect,
    /// End the Pulsar thread.
    Shutdown,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A profile pointing at a broker, on the port a Pulsar profile starts on.
    fn conn(host: &str) -> ConnConfig {
        ConnConfig {
            host: host.to_owned(),
            port: 8080,
            ..ConnConfig::default()
        }
    }

    // A bare host has to get the scheme `encrypt` asks for and the profile's port, or the client
    // talks plain HTTP to a TLS port, or knocks on another broker's port.
    #[test]
    fn a_bare_host_gets_scheme_and_port() {
        assert_eq!(
            PulsarConfig::from_conn(&conn("pulsar.example.test")).base_url,
            "http://pulsar.example.test:8080"
        );
        let tls = ConnConfig {
            encrypt: true,
            ..conn("pulsar.example.test")
        };
        assert_eq!(
            PulsarConfig::from_conn(&tls).base_url,
            "https://pulsar.example.test:8080"
        );
        assert_eq!(
            PulsarConfig::from_conn(&conn("::1")).base_url,
            "http://[::1]:8080"
        );
    }

    // The CE proxy is plain HTTP on port 80 under a path: the pasted URL is the base URL, prefix
    // and all, and a trailing `/` would double up with the request path's.
    #[test]
    fn a_url_host_is_the_base_url_as_given() {
        let cfg = ConnConfig {
            encrypt: true,
            ..conn("http://pulsar-proxy.tst.k8s.example.test/")
        };
        assert_eq!(
            PulsarConfig::from_conn(&cfg).base_url,
            "http://pulsar-proxy.tst.k8s.example.test"
        );
    }

    // The base url is the history key's server_name: a profile stored with `u:p@` in its host leaks
    // that password into the history table.
    #[test]
    fn userinfo_in_a_url_host_never_reaches_the_base_url() {
        let cfg = conn("http://u:p@example.test:8080/admin");
        assert_eq!(
            PulsarConfig::from_conn(&cfg).base_url,
            "http://example.test:8080/admin"
        );
    }

    // A CE broker is reached for the audience `pulsar`: minting for another audience gets a token
    // the broker refuses, and an empty audience is no audience at all.
    #[test]
    fn an_empty_audience_asks_for_pulsar() {
        assert_eq!(PulsarConfig::from_conn(&conn("a.test")).audience, "pulsar");
        let named = ConnConfig {
            audience: Some(" other ".to_owned()),
            ..conn("a.test")
        };
        assert_eq!(PulsarConfig::from_conn(&named).audience, "other");
    }

    // The tenant and namespace filter the profile typed has to reach the worker, and say what the
    // profile browses nothing of when only one of them is filled in.
    #[test]
    fn the_scope_names_the_tenant_and_namespace_as_the_broker_names_them() {
        let both = ConnConfig {
            tenant: Some(" acerta ".to_owned()),
            namespace: Some(" ce-calendar ".to_owned()),
            ..conn("a.test")
        };
        assert_eq!(PulsarConfig::from_conn(&both).scope(), "acerta/ce-calendar");
        let tenant_only = ConnConfig {
            tenant: Some("acerta".to_owned()),
            ..conn("a.test")
        };
        assert_eq!(PulsarConfig::from_conn(&tenant_only).scope(), "acerta");
        let namespace_only = ConnConfig {
            namespace: Some("ce-calendar".to_owned()),
            ..conn("a.test")
        };
        assert_eq!(PulsarConfig::from_conn(&namespace_only).scope(), "");
        assert_eq!(PulsarConfig::from_conn(&conn("a.test")).scope(), "");
    }

    // A service account is only there when the profile names an issuer: one on None must send no
    // Authorization header, one with an issuer must send one.
    #[test]
    fn an_issuer_makes_the_profile_a_service_account() {
        assert!(!PulsarConfig::from_conn(&conn("a.test")).service_account());
        let account = ConnConfig {
            issuer_url: Some("https://signin.example.test/am/oauth2".to_owned()),
            user: "ce-pulsar-dashboard-service".to_owned(),
            password: "secret".to_owned(),
            ..conn("a.test")
        };
        let config = PulsarConfig::from_conn(&account);
        assert!(config.service_account());
        assert_eq!(config.client_id, "ce-pulsar-dashboard-service");
        assert_eq!(config.client_secret, "secret");
    }

    // A profile switched to no authentication keeps its issuer and its client id in the row: taken as
    // a service account, the thread mints a token and hands it to a broker that asked for none.
    #[test]
    fn no_authentication_sends_no_issuer_and_no_credentials() {
        let none = ConnConfig {
            auth: Auth::None,
            issuer_url: Some("https://signin.example.test/am/oauth2".to_owned()),
            user: "ce-pulsar-dashboard-service".to_owned(),
            password: "secret".to_owned(),
            audience: Some("pulsar-tst".to_owned()),
            ..conn("a.test")
        };
        let config = PulsarConfig::from_conn(&none);

        assert!(!config.service_account(), "nothing is minted");
        assert!(config.issuer_url.is_empty(), "{config:?}");
        assert!(config.client_id.is_empty(), "{config:?}");
        assert!(config.client_secret.is_empty(), "{config:?}");
    }

    // The credentials must never reach a log line or a panic message.
    #[test]
    fn debug_prints_the_client_secret_as_stars() {
        let cfg = PulsarConfig {
            base_url: "http://a.test:8080".to_owned(),
            client_id: "svc".to_owned(),
            client_secret: "hunter2".to_owned(),
            audience: "pulsar".to_owned(),
            ..PulsarConfig::default()
        };
        let debug = format!("{cfg:?}");
        assert!(!debug.contains("hunter2"), "{debug}");
        assert!(debug.contains(r#"client_secret: "***""#), "{debug}");
    }
}
