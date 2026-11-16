//! The Pulsar read-only gate: a request reaches the broker only when its method, its path and the
//! query keys it carries are all on the list of reads. Anything the list does not name is refused.

use crate::engine::event::Refused;
use crate::engine::http::percent_decode;
use crate::pulsar::protocol::{Method, PulsarRequest};

/// One entry of the allow list: the path as `/`-separated segments, `*` standing for exactly one
/// name, and the query keys that entry may carry.
struct Rule {
    /// The path segments, from `admin` on; `*` matches one segment of any name.
    segments: &'static [&'static str],
    /// The query keys this entry accepts; a request carrying any other key is refused.
    query: &'static [&'static str],
}

/// Every request the app makes of a broker: metadata reads, in-memory counters and direct ledger
/// reads. Deliberately absent is the subscription peek (`…/subscription/{sub}/position/{n}`), which
/// creates a subscription when it is missing, and every query parameter that makes the broker act.
const READS: &[Rule] = &[
    Rule {
        segments: &["admin", "v2", "tenants"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "namespaces", "*"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "partitioned"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "partitions"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "stats"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "internalStats"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "subscriptions"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "backlog"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "lastMessageId"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "messageid", "*"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "examinemessage"],
        query: &["initialPosition", "messagePosition"],
    },
    Rule {
        segments: &[
            "admin",
            "v2",
            "persistent",
            "*",
            "*",
            "*",
            "ledger",
            "*",
            "entry",
            "*",
        ],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "namespaces", "*", "*", "permissions"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "persistent", "*", "*", "*", "permissions"],
        query: &[],
    },
    Rule {
        segments: &["admin", "v2", "brokers", "version"],
        query: &[],
    },
];

/// Ok when `req` is a GET on an entry of [`READS`] carrying only that entry's query keys; anything
/// else is refused, so a path the list does not name never reaches a socket.
pub fn check(req: &PulsarRequest) -> Result<(), Refused> {
    if req.method != Method::Get {
        return Err(refused(req.method, &req.path, "is not a GET"));
    }
    let (raw_path, query) = match req.path.split_once('?') {
        Some((path, query)) => (path, query),
        None => (req.path.as_str(), ""),
    };
    let Some(decoded) = percent_decode(raw_path) else {
        return Err(refused(
            req.method,
            raw_path,
            "has a path that cannot be decoded",
        ));
    };
    let segments: Vec<&str> = decoded.split('/').filter(|s| !s.is_empty()).collect();
    if segments
        .iter()
        .any(|segment| *segment == ".." || *segment == ".")
    {
        return Err(refused(
            req.method,
            &decoded,
            "with a .. segment leaves the base URL",
        ));
    }
    if segments.iter().any(|segment| segment.contains('*')) {
        return Err(refused(
            req.method,
            &decoded,
            "names a wildcard the list cannot judge",
        ));
    }
    let path = format!("/{}", segments.join("/"));
    let Some(rule) = READS.iter().find(|rule| covers(&segments, rule)) else {
        return Err(refused(req.method, &path, "is not on the read-only list"));
    };
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let name = pair.split('=').next().unwrap_or_default();
        let Some(name) = percent_decode(name) else {
            return Err(refused(
                req.method,
                &path,
                "has a query string that cannot be decoded",
            ));
        };
        if !rule.query.contains(&name.as_str()) {
            return Err(refused(
                req.method,
                &path,
                &format!("with {name} makes the broker act on the topic"),
            ));
        }
    }
    Ok(())
}

/// Whether `segments` is the rule's path: same length, every segment the segment the rule names or
/// one of the `*` placeholders.
fn covers(segments: &[&str], rule: &Rule) -> bool {
    segments.len() == rule.segments.len()
        && segments
            .iter()
            .zip(rule.segments)
            .all(|(got, wanted)| *wanted == "*" || got == wanted)
}

/// A refusal naming the method and the path it judged.
fn refused(method: Method, path: &str, why: &str) -> Refused {
    Refused(format!("{} {path} {why}", method.name()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pulsar::protocol::Method;

    /// The gate's verdict on one `METHOD path`, as the user reads it.
    fn verdict(method: Method, path: &str) -> Result<(), Refused> {
        check(&PulsarRequest {
            method,
            path: path.to_owned(),
        })
    }

    // Every call the app makes of a broker has to be on the list: a topic or a subscription the
    // tree asks for and the gate refuses is a hole in the browser, not a safety win.
    #[test]
    fn the_list_holds_every_call_the_analysis_names() {
        for path in [
            "/admin/v2/tenants",
            "/admin/v2/namespaces/acerta",
            "/admin/v2/persistent/acerta/ce-calendar",
            "/admin/v2/persistent/acerta/ce-calendar/partitioned",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/partitions",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/stats",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/internalStats",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/subscriptions",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/backlog",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/lastMessageId",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/messageid/1700000000000",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/examinemessage?initialPosition=latest&messagePosition=3",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/ledger/12/entry/3",
            "/admin/v2/namespaces/acerta/ce-calendar/permissions",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/permissions",
            "/admin/v2/brokers/version",
        ] {
            assert_eq!(verdict(Method::Get, path), Ok(()), "{path}");
        }
    }

    // The list fails closed: a write, an endpoint of another API version, the subscription peek
    // (which creates a subscription), a query parameter that makes the broker act, or a path nobody
    // named has to be refused before a byte of it goes out.
    #[test]
    fn anything_off_the_list_is_refused() {
        let refused = [
            (Method::Post, "/admin/v2/persistent/a/b/c"),
            (Method::Put, "/admin/v2/persistent/a/b/c/partitions"),
            (Method::Delete, "/admin/v2/persistent/a/b/c"),
            (Method::Head, "/admin/v2/tenants"),
            (
                Method::Get,
                "/admin/v3/functions/public/default/f/create-function",
            ),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/subscription/s/position/1",
            ),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/partitions?checkAllowAutoCreation=true",
            ),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/stats?getPreciseBacklog=true",
            ),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/stats?subscriptionBacklogSize=true",
            ),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/stats?authoritative=true",
            ),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/permissions?authoritative=true",
            ),
            (Method::Get, "/admin/v2/namespaces"),
            (Method::Get, "/lookup/v2/topic/persistent/a/b/c"),
            (
                Method::Get,
                "/admin/v2/persistent/a/b/c/subscription/s/skip_all",
            ),
            (Method::Get, "/admin/v2/persistent/a/b/*/stats"),
            (Method::Get, "/admin/v2/../../etc/passwd"),
            (Method::Get, "/admin/v2/tenants%2e%2e"),
        ];
        for (method, path) in refused {
            let error = verdict(method, path).expect_err("off the list");
            assert!(
                error.to_string().starts_with("read-only connection: "),
                "{path}: {error}"
            );
        }
    }

    // A query key spelled through an escape (`%61uthoritative`) is the same key: a gate that only
    // compared the raw text lets the parameter through and the broker acts on the topic.
    #[test]
    fn a_query_key_written_as_escapes_is_still_judged() {
        let error = verdict(
            Method::Get,
            "/admin/v2/persistent/a/b/c/stats?%67etPreciseBacklog=true",
        )
        .expect_err("escaped key");
        assert_eq!(
            error.to_string(),
            "read-only connection: GET /admin/v2/persistent/a/b/c/stats with getPreciseBacklog makes the broker act on the topic"
        );
    }
}
