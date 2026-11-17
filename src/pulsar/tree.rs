//! What the topic tree and the topic page ask a broker for: the node it opened, the requests that
//! answer it, and what the broker's JSON says of the topics under it. Every request built here is a
//! GET on a path the read-only list names, with no query parameter that makes the broker act.

use serde_json::Value;

use crate::engine::event::Item;
use crate::pulsar::protocol::{Method, PulsarRequest};

/// The most partitions of one topic whose stats the tree reads: a topic split over more is shown by
/// its partition count alone, because one request per partition would hold the broker thread.
pub const MAX_STATS: u64 = 64;

/// Shown as what a topic is when the namespace lists it as partitioned and its own answer has not
/// come back yet.
pub const PARTITIONED: &str = "partitioned";

/// One node of the topic tree whose children the tree asks the broker for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopicNode {
    /// Every tenant of the broker: the roots of a tree with no scope of its own.
    Tenants,
    /// Every namespace of one tenant.
    Namespaces {
        /// The tenant whose namespaces to list.
        tenant: String,
    },
    /// Every topic of one namespace, partitioned ones as one row each.
    Topics {
        /// The tenant of the namespace.
        tenant: String,
        /// The namespace whose topics to list.
        namespace: String,
    },
    /// One topic: its partition count, its backlog and its subscriptions.
    Topic {
        /// The topic as the admin API names it in a path: `tenant/namespace/name`.
        topic: String,
    },
}

impl TopicNode {
    /// Where the node hangs in the tree, which is what the tree keys its answers by: `` for the
    /// tenants, then the tenant, `tenant/namespace`, `tenant/namespace/topic`.
    pub fn key(&self) -> String {
        match self {
            TopicNode::Tenants => String::new(),
            TopicNode::Namespaces { tenant } => tenant.clone(),
            TopicNode::Topics { tenant, namespace } => format!("{tenant}/{namespace}"),
            TopicNode::Topic { topic } => topic.clone(),
        }
    }

    /// The requests this node's answer is read from, in the order they go out: a topic asks for its
    /// partition metadata, whose answer says whose stats to ask for next.
    pub fn requests(&self) -> Vec<PulsarRequest> {
        match self {
            TopicNode::Tenants => vec![get("/admin/v2/tenants".to_owned())],
            TopicNode::Namespaces { tenant } => {
                vec![get(format!("/admin/v2/namespaces/{tenant}"))]
            }
            TopicNode::Topics { tenant, namespace } => vec![
                get(format!("/admin/v2/persistent/{tenant}/{namespace}")),
                get(format!(
                    "/admin/v2/persistent/{tenant}/{namespace}/partitioned"
                )),
            ],
            TopicNode::Topic { topic } => {
                vec![get(format!("/admin/v2/persistent/{topic}/partitions"))]
            }
        }
    }

    /// The requests for the stats of `topic`: its own when its partition count says it is whole, and
    /// one per partition otherwise — a broker keeps a partitioned topic's stats on its partitions and
    /// answers its bare name with "Topic not found".
    pub fn stats_requests(topic: &str, partitions: u64) -> Vec<PulsarRequest> {
        if partitions == 0 {
            return vec![get(format!("/admin/v2/persistent/{topic}/stats"))];
        }
        (0..partitions.min(MAX_STATS))
            .map(|part| {
                get(format!(
                    "/admin/v2/persistent/{topic}-partition-{part}/stats"
                ))
            })
            .collect()
    }
}

/// The one request a topic page reads its figures from: `partitioned-stats` for a topic the broker
/// splits over partitions, whose answer already sums them, and `stats` for a whole one.
pub fn page_request(topic: &str, partitioned: bool) -> PulsarRequest {
    let tail = if partitioned {
        "partitioned-stats"
    } else {
        "stats"
    };
    get(format!("/admin/v2/persistent/{topic}/{tail}"))
}

/// What one topic's stats answer says of it, the rates and storage as the broker sums them over the
/// partitions it read them from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopicStats {
    /// The topic as the admin API names it in a path: `tenant/namespace/name`.
    pub topic: String,
    /// The partitions the topic is split over; 0 when it is one whole topic.
    pub partitions: u64,
    /// Messages per second the topic takes in.
    pub rate_in: f64,
    /// Messages per second its subscriptions take out.
    pub rate_out: f64,
    /// Bytes the topic's ledgers hold.
    pub storage: u64,
    /// Messages waiting for all its subscriptions together.
    pub backlog: u64,
    /// The schema type the broker names for the topic; None when its answer names none.
    pub schema: Option<String>,
    /// Its subscriptions, by name.
    pub subscriptions: Vec<Subscription>,
    /// Milliseconds since the unix epoch the broker answered: the page says when its figures are of.
    pub read_at: i64,
}

/// One subscription of one topic: what the stats answer says of it, summed over the partitions those
/// stats were read from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Subscription {
    /// The subscription's name, as the broker lists it.
    pub name: String,
    /// The type the broker names for it — `Exclusive`, `Shared`, `Failover`, `Key_Shared` — empty
    /// when its answer names none.
    pub kind: String,
    /// Consumers reading it.
    pub consumers: u64,
    /// Messages waiting for it.
    pub backlog: u64,
    /// Messages per second it takes out.
    pub rate_out: f64,
}

/// What a topic's stats answer says the page shows: the broker's own sums, and its subscriptions by
/// name, each with the consumers its answer lists for it.
pub fn topic_stats(topic: &str, body: &Value, read_at: i64) -> TopicStats {
    // A partitioned topic's answer names its partitions as an object of one entry per partition; a
    // whole topic's answer names none.
    let partitions = match body.get("partitions") {
        Some(Value::Object(parts)) => parts.len() as u64,
        Some(_) => body["partitions"].as_u64().unwrap_or_default(),
        None => 0,
    };
    let mut subscriptions: Vec<Subscription> = body["subscriptions"]
        .as_object()
        .map(|entries| {
            entries
                .iter()
                .map(|(name, entry)| Subscription {
                    name: name.clone(),
                    kind: entry["type"].as_str().unwrap_or_default().to_owned(),
                    consumers: consumers_of(entry),
                    backlog: entry["msgBacklog"].as_u64().unwrap_or_default(),
                    rate_out: entry["msgRateOut"].as_f64().unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    subscriptions.sort_by(|a, b| a.name.cmp(&b.name));
    TopicStats {
        topic: topic.to_owned(),
        partitions,
        rate_in: body["msgRateIn"].as_f64().unwrap_or_default(),
        rate_out: body["msgRateOut"].as_f64().unwrap_or_default(),
        storage: body["storageSize"].as_u64().unwrap_or_default(),
        backlog: subscriptions.iter().map(|held| held.backlog).sum(),
        schema: body["schemaType"].as_str().map(str::to_owned),
        subscriptions,
        read_at,
    }
}

/// How many consumers one subscription entry of a stats answer lists: the broker's own count when it
/// gives one, else the consumers it names.
fn consumers_of(entry: &Value) -> u64 {
    match entry["numberOfConsumers"].as_u64() {
        Some(count) => count,
        None => entry["consumers"]
            .as_array()
            .map_or(0, |list| list.len() as u64),
    }
}

/// The children a tenants, namespaces or topics answer names, by the bare name the tree shows them
/// under and sorted by it. A partitioned topic is one row: the broker lists its partitions among the
/// namespace's topics, and its base name among the partitioned ones.
pub fn children(node: &TopicNode, bodies: &[Value]) -> Vec<Item> {
    let names = |body: &Value| -> Vec<String> {
        body.as_array()
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| row.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let items = match node {
        TopicNode::Tenants => names(bodies.first().unwrap_or(&Value::Null))
            .into_iter()
            .map(|tenant| Item {
                name: tenant,
                detail: String::new(),
            })
            .collect(),
        TopicNode::Namespaces { tenant } => names(bodies.first().unwrap_or(&Value::Null))
            .into_iter()
            .map(|namespace| Item {
                name: namespace
                    .strip_prefix(&format!("{tenant}/"))
                    .unwrap_or(&namespace)
                    .to_owned(),
                detail: String::new(),
            })
            .collect(),
        TopicNode::Topics { .. } => {
            let listed = names(bodies.first().unwrap_or(&Value::Null));
            let partitioned: Vec<String> = names(bodies.get(1).unwrap_or(&Value::Null))
                .into_iter()
                .map(|topic| without_scheme(&topic))
                .collect();
            let mut items: Vec<Item> = Vec::new();
            for topic in listed {
                let path = without_scheme(&topic);
                let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
                // A partition of a topic the partitioned list names is that topic's row, not a row
                // of its own; a topic whose own name only looks like a partition keeps its row.
                let part =
                    partition_base(&path).filter(|base| partitioned.iter().any(|b| b == base));
                let (name, base) = match part {
                    Some(base) => (base.rsplit('/').next().unwrap_or(base).to_owned(), true),
                    None => (name, partitioned.contains(&path)),
                };
                let detail = if base {
                    PARTITIONED.to_owned()
                } else {
                    String::new()
                };
                if !items.iter().any(|held| held.name == name) {
                    items.push(Item { name, detail });
                }
            }
            items
        }
        TopicNode::Topic { .. } => Vec::new(),
    };
    let mut items = items;
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}

/// What one topic's partition metadata and its partitions' stats say of it: how many parts it is
/// split over, how many messages wait for its subscriptions, and those subscriptions by name.
pub fn detail(metadata: &Value, stats: &[Value]) -> TopicDetail {
    let partitions = metadata["partitions"].as_u64().unwrap_or_default();
    let mut subscriptions: Vec<Subscription> = Vec::new();
    for body in stats {
        let Some(entries) = body["subscriptions"].as_object() else {
            continue;
        };
        for (name, entry) in entries {
            let backlog = entry["msgBacklog"].as_u64().unwrap_or_default();
            let consumers = consumers_of(entry);
            match subscriptions.iter_mut().find(|held| held.name == *name) {
                Some(held) => {
                    held.backlog += backlog;
                    held.consumers += consumers;
                }
                None => subscriptions.push(Subscription {
                    name: name.clone(),
                    backlog,
                    consumers,
                    ..Subscription::default()
                }),
            }
        }
    }
    subscriptions.sort_by(|a, b| a.name.cmp(&b.name));
    TopicDetail {
        partitions,
        backlog: subscriptions.iter().map(|held| held.backlog).sum(),
        subscriptions: subscriptions
            .into_iter()
            .map(|held| Item {
                name: held.name,
                detail: format!("backlog {} · consumers {}", held.backlog, held.consumers),
            })
            .collect(),
    }
}

/// What a topic-tree node's answer brings the tree.
#[derive(Clone, Debug, PartialEq)]
pub enum TopicAnswer {
    /// The node's children: tenants, namespaces or topics.
    Children(Vec<Item>),
    /// One topic: its parts, its backlog and its subscriptions.
    Topic(TopicDetail),
}

/// What the tree shows of one topic besides its name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopicDetail {
    /// The partitions the topic is split over; 0 when it is one whole topic.
    pub partitions: u64,
    /// The messages waiting for all its subscriptions together.
    pub backlog: u64,
    /// Its subscriptions, by name, with their backlog and consumer count.
    pub subscriptions: Vec<Item>,
}

/// `topic` as the admin API names it in a path, without the `persistent://` the broker's lists carry.
fn without_scheme(topic: &str) -> String {
    topic
        .strip_prefix("persistent://")
        .unwrap_or(topic)
        .to_owned()
}

/// The topic `path` is a partition of, when it ends in `-partition-` and digits: `public/default
/// /orders-partition-2` is a partition of `public/default/orders`.
fn partition_base(path: &str) -> Option<&str> {
    let (base, number) = path.rsplit_once("-partition-")?;
    (!base.is_empty() && number.chars().all(|digit| digit.is_ascii_digit())).then_some(base)
}

/// One GET on `path`: the tree reads nothing else of a broker.
fn get(path: String) -> PulsarRequest {
    PulsarRequest {
        method: Method::Get,
        path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pulsar::readonly::check;

    /// The verdict of the read-only gate on every request a tree node builds.
    fn gate(node: &TopicNode) -> Vec<Result<(), String>> {
        node.requests()
            .iter()
            .map(|req| check(req).map_err(|refused| refused.to_string()))
            .collect()
    }

    // A tree request that the gate refuses is a hole in the browser, and one that carries
    // `checkAllowAutoCreation` makes the broker create the topic it only meant to look at.
    #[test]
    fn every_request_the_tree_builds_passes_the_gate_without_a_query() {
        let nodes = [
            TopicNode::Tenants,
            TopicNode::Namespaces {
                tenant: "acerta".to_owned(),
            },
            TopicNode::Topics {
                tenant: "acerta".to_owned(),
                namespace: "ce-calendar".to_owned(),
            },
            TopicNode::Topic {
                topic: "acerta/ce-calendar/orders".to_owned(),
            },
        ];
        for node in &nodes {
            let verdicts = gate(node);
            assert!(verdicts.iter().all(Result::is_ok), "{node:?}: {verdicts:?}");
        }

        let stats = TopicNode::stats_requests("acerta/ce-calendar/orders", 3);
        let verdicts: Vec<Result<(), String>> = stats
            .iter()
            .map(|req| check(req).map_err(|refused| refused.to_string()))
            .collect();
        assert!(verdicts.iter().all(Result::is_ok), "{verdicts:?}");

        let paths: Vec<String> = nodes
            .iter()
            .flat_map(|node| node.requests())
            .chain(stats)
            .chain([
                page_request("acerta/ce-calendar/orders", true),
                page_request("acerta/ce-calendar/audit", false),
            ])
            .map(|req| req.path)
            .collect();
        assert!(
            !paths.iter().any(|path| path.contains('?')),
            "no request carries a query: {paths:?}"
        );
        assert_eq!(
            paths,
            [
                "/admin/v2/tenants",
                "/admin/v2/namespaces/acerta",
                "/admin/v2/persistent/acerta/ce-calendar",
                "/admin/v2/persistent/acerta/ce-calendar/partitioned",
                "/admin/v2/persistent/acerta/ce-calendar/orders/partitions",
                "/admin/v2/persistent/acerta/ce-calendar/orders-partition-0/stats",
                "/admin/v2/persistent/acerta/ce-calendar/orders-partition-1/stats",
                "/admin/v2/persistent/acerta/ce-calendar/orders-partition-2/stats",
                "/admin/v2/persistent/acerta/ce-calendar/orders/partitioned-stats",
                "/admin/v2/persistent/acerta/ce-calendar/audit/stats",
            ]
        );
    }

    // A whole topic keeps its stats on its own name; asking a partition of it asks for a topic that
    // does not exist, and a walk of thousands of partitions would hold the broker thread for minutes.
    #[test]
    fn a_whole_topic_answers_its_stats_itself_and_a_wide_one_stops_counting() {
        assert_eq!(
            TopicNode::stats_requests("public/default/audit", 0)[0].path,
            "/admin/v2/persistent/public/default/audit/stats"
        );
        assert_eq!(
            TopicNode::stats_requests("public/default/audit", 2).len(),
            2,
            "one request per partition"
        );
        assert_eq!(
            TopicNode::stats_requests("public/default/audit", 10_000).len(),
            MAX_STATS as usize,
            "a topic over MAX_STATS partitions is read by its count alone"
        );
    }

    // The broker lists a partitioned topic as its partitions: one row per partition hides the topic,
    // and a topic whose name only looks like a partition must not fold away.
    #[test]
    fn a_partitioned_topic_is_one_row_and_its_partitions_are_not_rows() {
        let node = TopicNode::Topics {
            tenant: "public".to_owned(),
            namespace: "default".to_owned(),
        };
        let listed = serde_json::json!([
            "persistent://public/default/orders-partition-0",
            "persistent://public/default/orders-partition-1",
            "persistent://public/default/audit",
            "persistent://public/default/ledger-partition-9",
        ]);
        let partitioned = serde_json::json!(["persistent://public/default/orders"]);
        let items = children(&node, &[listed, partitioned]);
        let shown: Vec<(&str, &str)> = items
            .iter()
            .map(|item| (item.name.as_str(), item.detail.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                ("audit", ""),
                ("ledger-partition-9", ""),
                ("orders", PARTITIONED),
            ]
        );
    }

    // A stats answer of one partition names its subscriptions; a topic split over partitions has the
    // same subscription on every one of them, and the tree shows it once with their totals.
    #[test]
    fn a_subscription_spreading_its_partitions_is_counted_once_with_its_totals() {
        let stats = [
            serde_json::json!({"subscriptions": {"s1": {"msgBacklog": 4, "consumers": [{}]}}}),
            serde_json::json!({"subscriptions": {
                "s1": {"msgBacklog": 6, "numberOfConsumers": 2},
                "dlq": {"msgBacklog": 1, "consumers": []}
            }}),
        ];
        let detail = detail(&serde_json::json!({"partitions": 2}), &stats);
        assert_eq!(detail.partitions, 2);
        assert_eq!(detail.backlog, 11);
        let shown: Vec<(&str, &str)> = detail
            .subscriptions
            .iter()
            .map(|item| (item.name.as_str(), item.detail.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                ("dlq", "backlog 1 · consumers 0"),
                ("s1", "backlog 10 · consumers 3"),
            ]
        );
    }

    // A broker that answers a listing with something that is not an array, or a topic name without
    // its scheme, still has to leave a tree rather than a panic or an empty node.
    #[test]
    fn an_answer_that_is_not_the_array_the_api_promises_leaves_a_tree() {
        let tenants = TopicNode::Tenants;
        assert!(children(&tenants, &[serde_json::json!(null)]).is_empty());
        assert!(children(&tenants, &[]).is_empty());
        let node = TopicNode::Topics {
            tenant: "public".to_owned(),
            namespace: "default".to_owned(),
        };
        let items = children(
            &node,
            &[
                serde_json::json!(["public/default/bare"]),
                serde_json::json!([]),
            ],
        );
        assert_eq!(items[0].name, "bare");
        assert!(
            detail(&serde_json::json!(null), &[serde_json::json!("nope")])
                .subscriptions
                .is_empty()
        );
    }

    // A partitioned topic's answer holds its figures as the broker's own sums and names its
    // partitions as one entry per partition: counting a field that is not a number leaves the page
    // without a partition count, and a subscription whose consumers the answer lists instead of
    // counts reads as consumer-less, which is the warning the page draws.
    #[test]
    fn the_page_reads_the_brokers_sums_and_names_its_partitions_by_the_answer() {
        let stats = topic_stats(
            "public/default/orders",
            &serde_json::json!({
                "msgRateIn": 2.5,
                "msgRateOut": 1.5,
                "storageSize": 4096,
                "schemaType": "AVRO",
                "subscriptions": {
                    "s1": {
                        "type": "Exclusive",
                        "msgBacklog": 5,
                        "numberOfConsumers": 0,
                        "msgRateOut": 0.0
                    },
                    "dlq": {
                        "type": "Shared",
                        "msgBacklog": 2,
                        "consumers": [{"consumerId": "c"}],
                        "msgRateOut": 0.5
                    }
                },
                "partitions": {
                    "persistent://public/default/orders-partition-0": {"storageSize": 1024},
                    "persistent://public/default/orders-partition-1": {"storageSize": 2048},
                    "persistent://public/default/orders-partition-2": {"storageSize": 1024}
                }
            }),
            1_700_000_000_000,
        );
        assert_eq!(stats.topic, "public/default/orders");
        assert_eq!(stats.partitions, 3, "one entry per partition");
        assert_eq!(stats.rate_in, 2.5);
        assert_eq!(stats.rate_out, 1.5);
        assert_eq!(stats.storage, 4096, "the broker's sum, not one partition's");
        assert_eq!(stats.backlog, 7);
        assert_eq!(stats.schema.as_deref(), Some("AVRO"));
        assert_eq!(stats.read_at, 1_700_000_000_000);
        assert_eq!(
            stats.subscriptions,
            [
                Subscription {
                    name: "dlq".to_owned(),
                    kind: "Shared".to_owned(),
                    consumers: 1,
                    backlog: 2,
                    rate_out: 0.5,
                },
                Subscription {
                    name: "s1".to_owned(),
                    kind: "Exclusive".to_owned(),
                    consumers: 0,
                    backlog: 5,
                    rate_out: 0.0,
                },
            ]
        );
    }

    // A whole topic answers no partition map and a broker that knows no schema answers no schema
    // type: read as a count of nothing the page claims a topic of one is split, and a topic with no
    // subscription at all has to leave an empty list rather than a row of zeros.
    #[test]
    fn a_whole_topic_without_a_schema_or_a_subscription_counts_nothing() {
        let stats = topic_stats(
            "public/default/audit",
            &serde_json::json!({"msgRateIn": 0.0, "storageSize": 0, "subscriptions": {}}),
            1_700_000_000_000,
        );
        assert_eq!(stats.partitions, 0);
        assert_eq!(stats.schema, None);
        assert!(stats.subscriptions.is_empty());
        assert_eq!(stats.backlog, 0);
    }
}
