//! Renders `target/uat/steps.jsonl` (written by the UAT scenarios) to `target/uat/report.html`.
//!
//! `cargo run --example uat_report` after `cargo test --test uat -- --ignored --test-threads=1`.

use std::error::Error;
use std::fmt::Write;
use std::path::PathBuf;

use serde_json::Value;

/// One scenario of a run: its screenshots in order and whether it passed.
struct Scenario {
    name: String,
    steps: Vec<(String, String)>,
    passed: Option<bool>,
}

/// Groups the log lines by scenario; a `start` line drops what an earlier run of the same scenario logged.
fn parse(log: &str) -> Vec<Scenario> {
    let mut scenarios: Vec<Scenario> = Vec::new();
    for line in log.lines() {
        let Ok(entry) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(name) = entry["scenario"].as_str() else {
            continue;
        };
        let started = entry["start"].as_bool() == Some(true);
        let at = scenarios.iter().position(|scenario| scenario.name == name);
        if started {
            let fresh = Scenario {
                name: name.to_owned(),
                steps: Vec::new(),
                passed: None,
            };
            match at {
                Some(index) => scenarios[index] = fresh,
                None => scenarios.push(fresh),
            }
            continue;
        }
        let index = at.unwrap_or_else(|| {
            scenarios.push(Scenario {
                name: name.to_owned(),
                steps: Vec::new(),
                passed: None,
            });
            scenarios.len() - 1
        });
        let scenario = &mut scenarios[index];
        if let Some(passed) = entry["passed"].as_bool() {
            scenario.passed = Some(passed);
        } else if let (Some(step), Some(file)) = (entry["step"].as_str(), entry["file"].as_str()) {
            scenario.steps.push((step.to_owned(), file.to_owned()));
        }
    }
    scenarios
}

/// `text` with the characters HTML treats as markup escaped.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The report page: every scenario with its steps and screenshots, a failed one marked and ending on its last screenshot.
fn render(scenarios: &[Scenario]) -> String {
    let failed = scenarios
        .iter()
        .filter(|scenario| scenario.passed != Some(true))
        .count();
    let mut html = String::from(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n\
         <meta name=\"color-scheme\" content=\"dark\">\n<title>UAT report</title>\n<style>\n\
         :root{color-scheme:dark}\n\
         body{background:#0A0F1F;color:#E8EBF4;font:15px/1.5 system-ui,sans-serif;margin:0;padding:24px 32px}\n\
         h1,h2{color:#CFDDFF;font-style:italic;font-weight:600}\n\
         .summary{color:#98A2BF}\n\
         section{background:#121A33;border:1px solid #283358;border-radius:8px;padding:16px 20px;margin:20px 0}\n\
         .badge{font-size:12px;border-radius:4px;padding:2px 8px;margin-left:8px;font-style:normal;color:#0A0F1F}\n\
         .pass{background:#13E0B9}.fail{background:#FF6B9E}.unknown{background:#98A2BF}\n\
         ol{padding-left:22px}li{margin:14px 0}\n\
         img{display:block;max-width:100%;margin-top:6px;border:1px solid #283358;border-radius:4px}\n\
         .last{border-color:#FF6B9E}\n\
         </style></head><body>\n<h1>UAT report</h1>\n",
    );
    let _ = writeln!(
        html,
        "<p class=\"summary\">{} scenarios, {failed} not passed</p>",
        scenarios.len()
    );
    for scenario in scenarios {
        let (class, label) = match scenario.passed {
            Some(true) => ("pass", "passed"),
            Some(false) => ("fail", "failed"),
            None => ("unknown", "no result"),
        };
        let _ = writeln!(
            html,
            "<section><h2>{}<span class=\"badge {class}\">{label}</span></h2>\n<ol>",
            escape(&scenario.name)
        );
        for (index, (step, file)) in scenario.steps.iter().enumerate() {
            let last = index + 1 == scenario.steps.len() && scenario.passed != Some(true);
            let marker = if last { " last" } else { "" };
            let _ = writeln!(
                html,
                "<li>{}<img class=\"shot{marker}\" src=\"{}\" alt=\"{}\" loading=\"lazy\"></li>",
                escape(step),
                escape(file),
                escape(step)
            );
        }
        html.push_str("</ol></section>\n");
    }
    html.push_str("</body></html>\n");
    html
}

/// Reads the step log and writes the report beside it.
fn main() -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/uat");
    let log = std::fs::read_to_string(dir.join("steps.jsonl"))
        .map_err(|error| format!("no UAT run to report ({error}): run the uat tests first"))?;
    let scenarios = parse(&log);
    let report = dir.join("report.html");
    std::fs::write(&report, render(&scenarios))?;
    println!("{} scenarios -> {}", scenarios.len(), report.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The report of `log`.
    fn page(log: &str) -> String {
        render(&parse(log))
    }

    // A rerun of a scenario must replace the earlier run's steps.
    #[test]
    fn a_rerun_replaces_the_earlier_run() {
        let html = page(
            r#"{"scenario":"a","start":true}
{"scenario":"a","step":"old","file":"a/01-old.png"}
{"scenario":"a","passed":true}
{"scenario":"a","start":true}
{"scenario":"a","step":"new","file":"a/01-new.png"}
{"scenario":"a","passed":true}
"#,
        );
        assert!(!html.contains("01-old.png"));
        assert!(html.contains("01-new.png"));
        assert!(html.contains("1 scenarios, 0 not passed"));
    }

    // A failed scenario is marked failed and only its final shot is highlighted, steps in order.
    #[test]
    fn a_failed_scenario_ends_on_its_last_shot() {
        let html = page(
            r#"{"scenario":"a","start":true}
{"scenario":"a","step":"open","file":"a/01-open.png"}
{"scenario":"a","step":"run","file":"a/02-run.png"}
{"scenario":"a","passed":false}
"#,
        );
        assert!(html.contains("badge fail\">failed"));
        assert!(html.find("01-open.png") < html.find("02-run.png"));
        assert_eq!(html.matches("shot last").count(), 1);
        assert!(html.contains("shot last\" src=\"a/02-run.png"));
    }

    // A passed scenario is marked passed and highlights no shot; a scenario that never logged a result
    // (killed run) counts as not passed and shows its last shot; every scenario of the log is listed.
    #[test]
    fn every_scenario_is_listed_with_its_own_result() {
        let html = page(
            r#"{"scenario":"a","start":true}
{"scenario":"b","start":true}
{"scenario":"a","step":"one","file":"a/01-one.png"}
{"scenario":"b","step":"two","file":"b/01-two.png"}
{"scenario":"a","passed":true}
{"scenario":"c","start":true}
{"scenario":"c","passed":false}
"#,
        );
        assert!(html.contains("3 scenarios, 2 not passed"));
        assert!(html.contains("badge pass\">passed"));
        assert!(html.contains("badge unknown\">no result"));
        assert!(html.contains("shot\" src=\"a/01-one.png"));
        assert!(html.contains("shot last\" src=\"b/01-two.png"));
        assert!(html.contains("badge fail\">failed"));
    }

    // The page must stay dark, offline and escaped.
    #[test]
    fn the_page_is_dark_offline_and_escaped() {
        let html = page(
            r#"{"scenario":"a","start":true}
{"scenario":"a","step":"<run>","file":"a/01-run.png"}
{"scenario":"a","passed":true}
"#,
        );
        assert!(html.contains("color-scheme:dark"));
        assert!(html.contains("#0A0F1F"));
        assert!(html.contains("&lt;run&gt;"));
        assert!(!html.contains("http"));
    }
}
