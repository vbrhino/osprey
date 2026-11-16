//! Throwaway probe of the local broker's JSON shapes; deleted before the card lands.

use ureq::Agent;

const BASE: &str = "http://127.0.0.1:18080";

fn call(agent: &Agent, method: &str, path: &str, body: Option<&str>) -> (u16, String) {
    let mut builder = ureq::http::Request::builder().method(method).uri(format!("{BASE}{path}"));
    if body.is_some() {
        builder = builder.header("Content-Type", "application/json");
    }
    let request = builder.body(body.unwrap_or("").to_owned()).unwrap();
    let mut response = agent.run(request).unwrap();
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().unwrap();
    (status, text)
}

#[test]
#[ignore]
fn probe() {
    let agent = Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();
    for (method, path, body) in [
        (
            "GET",
            "/admin/v2/persistent/public/default/probe-audit-partition-0/subscription/s1/position/1",
            None,
        ),
    ] {
        let (status, text) = call(&agent, method, path, body);
        println!("{method} {path} -> {status} {}\n", &text[..text.len().min(200)]);
    }
    for path in [
        "/admin/v2/persistent/public/default/probe-audit-partition-0/stats",
        "/admin/v2/persistent/public/default/probe-audit-partition-0/subscriptions",
        "/admin/v2/persistent/public/default/probe-audit/subscriptions",
        "/admin/v2/persistent/public/default/probe-audit/partitions",
        "/admin/v2/persistent/public/default/probe-orders/stats/partitioned",
        "/admin/v2/persistent/public/default/probe-orders/partitionedMultiTopicsStats",
        "/admin/v2/persistent/public/default/probe-orders-partition-0/stats",
        "/admin/v2/persistent/public/default/probe-orders/backlog",
    ] {
        let (status, text) = call(&agent, "GET", path, None);
        println!("GET {path} -> {status}\n{}\n", &text[..text.len().min(1500)]);
    }
}
