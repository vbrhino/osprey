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
        segments: &[
            "admin",
            "v2",
            "persistent",
            "*",
            "*",
            "*",
            "partitioned-stats",
        ],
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
        segments: &["admin", "v2", "schemas", "*", "*", "*", "schema"],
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
    if raw_path.split('/').count() != decoded.split('/').count() {
        return Err(refused(
            req.method,
            &decoded,
            "has an escaped path separator the list cannot place",
        ));
    }
    if decoded.contains("//") {
        return Err(refused(req.method, &decoded, "has an empty path segment"));
    }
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
            "/admin/v2/persistent/acerta/ce-calendar/payroll/partitioned-stats",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/internalStats",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/subscriptions",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/backlog",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/lastMessageId",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/messageid/1700000000000",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/examinemessage?initialPosition=latest&messagePosition=3",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/ledger/12/entry/3",
            "/admin/v2/namespaces/acerta/ce-calendar/permissions",
            "/admin/v2/persistent/acerta/ce-calendar/payroll/permissions",
            "/admin/v2/schemas/acerta/ce-calendar/payroll/schema",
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
            (
                Method::Get,
                "/admin/v2/schemas/a/b/c/versions",
            ),
            (
                Method::Post,
                "/admin/v2/schemas/a/b/c/schema",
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

    // Every key of the query is judged, not the first one: a forbidden key behind an allowed one, a
    // key with no value, and a key the entry does not name are each a parameter the broker acts on.
    #[test]
    fn every_query_key_of_a_request_is_judged() {
        for query in [
            "?initialPosition=latest&authoritative=true",
            "?authoritative",
            "?Authoritative=true",
            "?%49nitialPosition=latest",
        ] {
            let path = format!("/admin/v2/persistent/a/b/c/examinemessage{query}");
            let error = verdict(Method::Get, &path).expect_err("a key off the entry's list");
            assert!(
                error.to_string().contains("makes the broker act"),
                "{path}: {error}"
            );
        }

        // A key one entry allows is still refused on an entry that allows none.
        let error = verdict(
            Method::Get,
            "/admin/v2/persistent/a/b/c/stats?initialPosition=latest",
        )
        .expect_err("stats takes no key");
        assert!(error.to_string().contains("initialPosition"), "{error}");
    }

    // A `..` is one segment, so the list's `*` would match it: `/admin/v2/namespaces/..` is the shape
    // that walks out of the base URL, written raw, escaped, or as a single dot.
    #[test]
    fn a_dot_segment_is_refused_where_a_star_would_match_it() {
        for path in [
            "/admin/v2/namespaces/..",
            "/admin/v2/namespaces/%2e%2e",
            "/admin/v2/namespaces/%2E%2E/permissions",
            "/admin/v2/namespaces/.",
            "/admin/v2/namespaces/public/%2e/permissions",
            "/admin/v2/tenants/%2e%2e/%2e%2e/admin/v3/x",
        ] {
            let error = verdict(Method::Get, path).expect_err("a dot segment");
            assert!(
                error.to_string().contains("leaves the base URL"),
                "{path}: {error}"
            );
        }
    }

    // A doubled slash and an escaped one are paths the broker routes differently from the collapsed
    // text the list judged; the gate refuses the difference instead of guessing which one it sent.
    #[test]
    fn a_path_whose_escapes_change_its_shape_is_refused() {
        for path in [
            "/admin/v2//tenants",
            "/admin/v2/persistent/public//c/stats",
            "/admin/v2/namespaces/public%2Fdefault/permissions",
            "/admin/v2/persistent/public/a%2fb/c/stats",
        ] {
            let error = verdict(Method::Get, path).expect_err("a path of a different shape");
            assert!(
                error.to_string().contains("empty path segment")
                    || error.to_string().contains("escaped path separator"),
                "{path}: {error}"
            );
        }
    }
}
