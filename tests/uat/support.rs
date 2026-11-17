//! The harness every scenario drives: the app on a temporary store and a keychain stand-in.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use osprey::conn::config::ConnConfig;
use osprey::store::db::Store;
use osprey::store::profiles::{Kind, Profile};
use osprey::store::secrets::SecretError;
use osprey::store::settings::SecretStore;
use osprey::ui::app::{App, Keychain};

/// The port of a SQL Server tunnel to a real server: no scenario connects to it.
const FORBIDDEN_PORT: u16 = 1433;
/// The port of the Redis server of this machine's other apps: no scenario writes to it.
const FORBIDDEN_REDIS_PORT: u16 = 6379;
/// The window every scenario runs in: large enough for the tree, the editor and the grid.
const WINDOW: egui::Vec2 = egui::vec2(1400.0, 900.0);
/// How long a click waits for its widget to be drawn.
const FIND: Duration = Duration::from_secs(10);
/// The pause between two frames while the app waits for its threads.
const TICK: Duration = Duration::from_millis(20);

/// How far one sideways scroll moves the content, in points.
const STEP: f32 = 100.0;

/// Whether `text` names the tree's row for `name`: the name alone, or the name behind the marks the
/// tree draws in front of it. A row is drawn as its kind glyph, and sometimes a star, glued to its
/// name (`src/ui/explorer.rs` `labelled`), so a scenario that names a row keeps working when the
/// glyph for that kind changes. Phosphor's codepoints are in the private-use area of the BMP
/// (`src/ui/icons.rs`).
fn row_name(text: Option<String>, name: &str) -> bool {
    text.is_some_and(|text| {
        match text.strip_suffix(name) {
            // the name alone, or the name behind nothing but glyphs and the gap between them
            Some(marks) => marks
                .chars()
                .all(|mark| mark == ' ' || ('\u{e000}'..='\u{f8ff}').contains(&mark)),
            None => false,
        }
    })
}

/// Passwords of the profiles of the running scenario, by profile id: what the keychain stand-in reads.
static PASSWORDS: Mutex<Option<HashMap<i64, String>>> = Mutex::new(None);

/// The keychain stand-in's read: the password `start` put in the map.
fn password(profile_id: i64) -> Result<Option<String>, SecretError> {
    let passwords = PASSWORDS
        .lock()
        .map_err(|_| SecretError("the password map is poisoned".to_owned()))?;
    Ok(passwords
        .as_ref()
        .and_then(|map| map.get(&profile_id).cloned()))
}

/// The keychain stand-in's write: a scenario never saves a password.
fn set_password(_: i64, _: &str) -> Result<(), SecretError> {
    Ok(())
}

/// The keychain stand-in's delete: a scenario never deletes a password.
fn delete_password(_: i64) -> Result<(), SecretError> {
    Ok(())
}

/// The SQL Server test login named by `MSSQL_TEST_*`, None when `MSSQL_TEST_PORT` is unset: the
/// scenario then has nothing to run against. Panics on port 1433.
pub fn mssql_server() -> Option<ConnConfig> {
    let port: u16 = std::env::var("MSSQL_TEST_PORT").ok()?.parse().ok()?;
    assert_ne!(
        port, FORBIDDEN_PORT,
        "port {FORBIDDEN_PORT} is a tunnel to a real server: UAT refuses it"
    );
    Some(ConnConfig {
        host: std::env::var("MSSQL_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
        port,
        user: "sa".to_owned(),
        trust_cert: true,
        ..ConnConfig::default()
    })
}

/// The Redis test server named by `REDIS_TEST_*`, None when `REDIS_TEST_PORT` is unset: the
/// scenario then has nothing to run against. Panics on port 6379.
pub fn redis_server() -> Option<ConnConfig> {
    let port: u16 = std::env::var("REDIS_TEST_PORT").ok()?.parse().ok()?;
    assert_ne!(
        port, FORBIDDEN_REDIS_PORT,
        "port {FORBIDDEN_REDIS_PORT} is not a scratch Redis server: UAT refuses it"
    );
    Some(ConnConfig {
        host: std::env::var("REDIS_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
        port,
        trust_cert: true,
        ..ConnConfig::default()
    })
}

/// The password of the test server of `kind`, from its `<ENGINE>_TEST_PASSWORD`.
fn test_password(kind: Kind) -> String {
    let variable = match kind {
        Kind::Mssql => "MSSQL_TEST_PASSWORD",
        Kind::Redis => "REDIS_TEST_PASSWORD",
        Kind::Elastic => "ES_TEST_PASSWORD",
        Kind::Pulsar => "PULSAR_TEST_PASSWORD",
    };
    std::env::var(variable).unwrap_or_default()
}

/// A unique directory under the system temp dir, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(scenario: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!(
            "osprey-uat-{scenario}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("a temporary store directory");
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The directory the screenshots and the step log of a run go to.
fn uat_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/uat")
}

/// The step logs this run already emptied.
static STARTED_LOGS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Appends one JSON line to `<dir>/steps.jsonl`, the log `examples/uat_report.rs` reads; the
/// first line of a run empties the log, so a removed scenario leaves no trace in the report.
fn log_line(dir: &Path, line: &serde_json::Value) {
    std::fs::create_dir_all(dir).expect("the uat directory");
    let mut started = STARTED_LOGS.lock().expect("the started logs");
    if !started.iter().any(|log| log == dir) {
        std::fs::write(dir.join("steps.jsonl"), "").expect("an emptied step log");
        started.push(dir.to_owned());
    }
    drop(started);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("steps.jsonl"))
        .expect("the step log");
    writeln!(log, "{line}").expect("a written log line");
}

/// `file` relative to `dir`, with forward slashes.
fn relative(dir: &Path, file: &Path) -> String {
    file.strip_prefix(dir)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

/// One scenario: the app in a test window, its screenshots, and the store it runs on.
pub struct Uat {
    harness: Harness<'static, App>,
    scenario: String,
    shots: usize,
    dir: PathBuf,
    _store_dir: TempDir,
}

impl Uat {
    /// The app on a fresh store holding `profiles`, their passwords served from the test env.
    pub fn start(scenario: &str, profiles: &[Profile]) -> Self {
        Self::start_in(uat_dir(), scenario, profiles)
    }

    /// `start`, with the screenshots and the step log under `dir`.
    fn start_in(dir: PathBuf, scenario: &str, profiles: &[Profile]) -> Self {
        let store_dir = TempDir::new(scenario);
        let store = Store::open(&store_dir.0.join("store.sqlite")).expect("a temporary store");
        // The scenarios run on the keychain stand-in: the store choice is made, no welcome dialog.
        store
            .set_secret_store(SecretStore::Os)
            .expect("the store choice");
        let mut passwords = HashMap::new();
        for profile in profiles {
            let id = store.save_profile(profile).expect("a saved profile");
            passwords.insert(id, test_password(profile.kind));
        }
        *PASSWORDS.lock().expect("the password map") = Some(passwords);
        let keychain = Keychain {
            password,
            set_password,
            delete_password,
        };
        let harness = Harness::builder()
            .with_size(WINDOW)
            .build_eframe(move |cc| App::with_env(&cc.egui_ctx, store, keychain));
        let mut uat = Self {
            harness,
            scenario: scenario.to_owned(),
            shots: 0,
            dir,
            _store_dir: store_dir,
        };
        uat.harness.run_steps(3);
        log_line(
            &uat.dir,
            &serde_json::json!({ "scenario": scenario, "start": true }),
        );
        uat
    }

    /// Clicks the widget labelled `label`, once it is drawn.
    pub fn click(&mut self, label: &str) {
        self.until_labelled(label);
        self.harness.get_by_label(label).click();
        self.harness.run_steps(2);
    }

    /// Clicks the tree row named `name`, once it is drawn and has stopped moving. The tree draws a
    /// row as its kind glyph followed by its name, and carries that name as the label of a branch
    /// (a database) or the value of a label (a schema, a table), so the scenario names the row and
    /// not the glyph in front of it. A label wins over a value: the database picker of the
    /// connection bar shows the open database as a value.
    pub fn click_row(&mut self, name: &str) {
        let deadline = Instant::now() + FIND;
        let mut at: Option<egui::Pos2> = None;
        loop {
            let labelled = self
                .harness
                .root()
                .children_recursive()
                .find(|node| row_name(node.accesskit_node().label(), name));
            let found = labelled.or_else(|| {
                self.harness
                    .root()
                    .children_recursive()
                    .find(|node| row_name(node.accesskit_node().value(), name))
            });
            if let Some(node) = found {
                // while the catalog answers arrive the tree is still drawing: a row only takes the
                // click aimed at it once it has stopped moving
                let center = node.rect().center();
                if at == Some(center) {
                    node.click();
                    break;
                }
                at = Some(center);
            } else {
                at = None;
            }
            assert!(
                Instant::now() < deadline,
                "{}: no tree row `{name}` within {FIND:?}; visible: {:#?}",
                self.scenario,
                self.texts()
            );
            self.harness.step();
            std::thread::sleep(TICK);
        }
        self.harness.run_steps(2);
    }

    /// Right-clicks the widget labelled `label`, once it is drawn: what opens its context menu.
    pub fn right_click(&mut self, label: &str) {
        self.until_labelled(label);
        self.harness.get_by_label(label).click_secondary();
        self.harness.run_steps(2);
    }

    /// Steps the app until a widget is labelled exactly `label`, for at most `FIND`: a value of the
    /// same text elsewhere (the database picker) does not count.
    fn until_labelled(&mut self, label: &str) {
        let deadline = Instant::now() + FIND;
        while self.harness.query_by_label(label).is_none() && Instant::now() < deadline {
            self.harness.step();
            std::thread::sleep(TICK);
        }
    }

    /// Scrolls the area under the widget labelled `anchor` sideways (right, or left) until some
    /// widget labelled `wanted` is drawn: a grid wider than the window keeps columns out of reach.
    pub fn scroll_until(&mut self, wanted: &str, anchor: &str, right: bool) {
        self.until_labelled(anchor);
        let at = self.harness.get_by_label(anchor).rect().center();
        self.harness.hover_at(at);
        let step = if right { -STEP } else { STEP };
        let deadline = Instant::now() + FIND;
        while self.harness.query_all_by_label(wanted).next().is_none() {
            assert!(
                Instant::now() < deadline,
                "{}: `{wanted}` never scrolled into view within {FIND:?}",
                self.scenario
            );
            self.harness.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(step, 0.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            self.harness.run_steps(2);
        }
    }

    /// Clicks the text box showing `hint` while empty, once it is drawn: a search box carries no
    /// label, only its placeholder.
    pub fn click_hint(&mut self, hint: &str) {
        let deadline = Instant::now() + FIND;
        loop {
            let found = self
                .harness
                .root()
                .children_recursive()
                .find(|node| node.accesskit_node().placeholder() == Some(hint));
            if let Some(node) = found {
                node.click();
                break;
            }
            assert!(
                Instant::now() < deadline,
                "{}: no box showing `{hint}` within {FIND:?}",
                self.scenario
            );
            self.harness.step();
            std::thread::sleep(TICK);
        }
        self.harness.run_steps(2);
    }

    /// Clicks the first widget whose label contains `text`, once one is drawn: a sorted column
    /// header carries its arrow, a key-tree folder carries the number of keys under it.
    pub fn click_containing(&mut self, text: &str) {
        let deadline = Instant::now() + FIND;
        while self
            .harness
            .query_all_by_label_contains(text)
            .next()
            .is_none()
            && Instant::now() < deadline
        {
            self.harness.step();
            std::thread::sleep(TICK);
        }
        match self.harness.query_all_by_label_contains(text).next() {
            Some(node) => node.click(),
            None => panic!(
                "{}: nothing labelled `{text}` within {FIND:?}",
                self.scenario
            ),
        }
        self.harness.run_steps(2);
    }

    /// Clicks into the query editor of the open tab: the only multi-line text box of the window,
    /// which carries no label.
    pub fn click_editor(&mut self) {
        self.harness
            .get_by_role(egui::accesskit::Role::MultilineTextInput)
            .click();
        self.harness.run_steps(2);
    }

    /// Types `text` into the focused widget.
    pub fn type_text(&mut self, text: &str) {
        self.harness.event(egui::Event::Text(text.to_owned()));
        self.harness.run_steps(2);
    }

    /// Presses and releases `key`.
    pub fn key(&mut self, key: egui::Key) {
        self.harness.key_press(key);
        self.harness.run_steps(2);
    }

    /// Steps the app until some node's label or value contains `text`; panics with every visible
    /// text when `timeout` passes first.
    pub fn wait_for(&mut self, text: &str, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while !self.sees(text) {
            if Instant::now() > deadline {
                panic!(
                    "{}: no `{text}` within {timeout:?}; visible: {:#?}",
                    self.scenario,
                    self.texts()
                );
            }
            self.harness.step();
            std::thread::sleep(TICK);
        }
    }

    /// Steps the app until the health pill shows figures, not the grey `?`; panics with every
    /// visible text when `timeout` passes first.
    pub fn wait_for_health(&mut self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while !(self.sees("Server health") && !self.sees("Server health unknown")) {
            if Instant::now() > deadline {
                panic!(
                    "{}: no health pill within {timeout:?}; visible: {:#?}",
                    self.scenario,
                    self.texts()
                );
            }
            self.harness.step();
            std::thread::sleep(TICK);
        }
    }

    /// Whether some node's label or value contains `text`.
    pub fn sees(&self, text: &str) -> bool {
        self.texts().iter().any(|shown| shown.contains(text))
    }

    /// Whether some node's label or value is exactly `text`: a grid cell rather than a word in a
    /// status line.
    pub fn sees_exactly(&self, text: &str) -> bool {
        self.texts().iter().any(|shown| shown == text)
    }

    /// Steps the app until the query editor holds `text`; panics with what it holds when `timeout`
    /// passes first.
    pub fn wait_for_editor(&mut self, text: &str, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while !self.editor_text().contains(text) {
            if Instant::now() > deadline {
                panic!(
                    "{}: the editor never held `{text}` within {timeout:?}; it holds `{}`",
                    self.scenario,
                    self.editor_text()
                );
            }
            self.harness.step();
            std::thread::sleep(TICK);
        }
    }

    /// What the query editor holds: the rows of its text box joined, so a wrapped line still reads
    /// as one.
    pub fn editor_text(&self) -> String {
        self.harness
            .query_by_role(egui::accesskit::Role::MultilineTextInput)
            .map(|editor| {
                editor
                    .children()
                    .filter_map(|row| {
                        let row = row.accesskit_node();
                        (row.role() == egui::accesskit::Role::TextRun)
                            .then(|| row.value())
                            .flatten()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The row of the connection bar: the row of its `Disconnect` button.
    fn bar_row(&self) -> Option<f64> {
        self.harness
            .query_by_label("Disconnect")
            .and_then(|node| node.accesskit_node().bounding_box())
            .map(|bar| (bar.y0 + bar.y1) / 2.0)
    }

    /// Clicks the pill of `environment` in the tab bar: the connection bar and every profile row of
    /// the tree carry a pill of the same name, and the tab bar's is the first one under the bar.
    pub fn click_tab_pill(&mut self, environment: &str) {
        let wanted = format!("environment {environment}");
        let deadline = Instant::now() + FIND;
        loop {
            let bar = self.bar_row();
            let pill = bar.and_then(|row| {
                self.harness
                    .query_all_by_label(&wanted)
                    .filter(|node| f64::from(node.rect().center().y) > row)
                    .min_by(|left, right| {
                        left.rect().center().y.total_cmp(&right.rect().center().y)
                    })
            });
            if let Some(node) = pill {
                node.click();
                break;
            }
            assert!(
                Instant::now() < deadline,
                "{}: no `{wanted}` pill in the tab bar within {FIND:?}",
                self.scenario
            );
            self.harness.step();
            std::thread::sleep(TICK);
        }
        self.harness.run_steps(2);
    }

    /// The labels and values of the connection bar: everything drawn on the row of its `Disconnect`
    /// button. Two connections can be open at once, so only the bar says which one the tab on
    /// screen runs in.
    pub fn bar_texts(&self) -> Vec<String> {
        let Some(row) = self.bar_row() else {
            return Vec::new();
        };
        self.harness
            .root()
            .children_recursive()
            .filter(|node| {
                node.accesskit_node()
                    .bounding_box()
                    .is_some_and(|box_| box_.y0 <= row && row <= box_.y1)
            })
            .flat_map(|node| {
                let node = node.accesskit_node();
                [node.label(), node.value()]
            })
            .flatten()
            .filter(|text| !text.is_empty())
            .collect()
    }

    /// The topmost visible text starting with `prefix`: the first cell of a column of the grid.
    pub fn first_text_starting_with(&self, prefix: &str) -> Option<String> {
        self.harness
            .root()
            .children_recursive()
            .filter_map(|node| {
                let node = node.accesskit_node();
                let top = node.bounding_box()?.y0;
                node.value()
                    .or_else(|| node.label())
                    .filter(|text| text.starts_with(prefix))
                    .map(|text| (top, text))
            })
            .min_by(|(top, _), (other, _)| top.total_cmp(other))
            .map(|(_, text)| text)
    }

    /// Every label and value of the window's accessibility tree.
    fn texts(&self) -> Vec<String> {
        self.harness
            .root()
            .children_recursive()
            .flat_map(|node| {
                let node = node.accesskit_node();
                [node.label(), node.value()]
            })
            .flatten()
            .filter(|text| !text.is_empty())
            .collect()
    }

    /// Renders the window to `target/uat/<scenario>/<nn>-<step>.png` and logs the step.
    pub fn shot(&mut self, step: &str) {
        self.shots += 1;
        let dir = self.dir.join(&self.scenario);
        std::fs::create_dir_all(&dir).expect("the screenshot directory");
        let path = dir.join(format!("{:02}-{step}.png", self.shots));
        let image = self.harness.render().expect("a rendered window");
        image.save(&path).expect("a saved screenshot");
        log_line(
            &self.dir,
            &serde_json::json!({
            "scenario": self.scenario,
            "step": step,
            "file": relative(&self.dir, &path),
            }),
        );
    }
}

impl Drop for Uat {
    fn drop(&mut self) {
        log_line(
            &self.dir,
            &serde_json::json!({
                "scenario": self.scenario,
                "passed": !std::thread::panicking(),
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The step log of `dir`, one JSON value per line.
    fn logged(dir: &Path) -> Vec<serde_json::Value> {
        std::fs::read_to_string(dir.join("steps.jsonl"))
            .expect("a step log")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect()
    }

    // The tree glues the glyph of a row's kind in front of its name, and a star in front of that, so
    // a scenario that names a row has to look through whatever marks precede it, and must not take a
    // row of another name that merely ends in it.
    #[test]
    fn a_tree_row_is_found_by_its_name_behind_its_glyphs() {
        assert!(
            row_name(Some("demo_shop".into()), "demo_shop"),
            "a row without a glyph"
        );
        assert!(
            row_name(Some("\u{e1de}demo_shop".into()), "demo_shop"),
            "a database row behind its glyph"
        );
        assert!(
            row_name(Some("\u{e46a}\u{e476}orders".into()), "orders"),
            "a starred table row behind its star and its glyph"
        );
        assert!(
            !row_name(Some("\u{e476}sales_orders".into()), "orders"),
            "a row of another name"
        );
        assert!(
            !row_name(Some("Recent orders".into()), "orders"),
            "a word in a longer name"
        );
        assert!(!row_name(None, "orders"), "a row without a name");
    }

    // An absolute path in the log would break the report opened from file://.
    #[test]
    fn a_screenshot_is_logged_relative_to_the_uat_directory() {
        let dir = Path::new("/uat");
        assert_eq!(
            relative(dir, &dir.join("scenario").join("01-step.png")),
            "scenario/01-step.png"
        );
    }

    // A panicking scenario logged as passed, or a passing one as failed, or under keys the report does
    // not read (`scenario`, `start`, `passed`), would put the wrong result on the report.
    #[test]
    fn a_scenario_logs_its_start_and_whether_it_panicked() {
        let dir = TempDir::new("result-log");
        drop(Uat::start_in(dir.0.clone(), "passes", &[]));
        let failed = std::panic::catch_unwind(|| {
            let _uat = Uat::start_in(dir.0.clone(), "fails", &[]);
            panic!("the scenario fails");
        });
        assert!(failed.is_err());
        assert_eq!(
            logged(&dir.0),
            [
                serde_json::json!({ "scenario": "passes", "start": true }),
                serde_json::json!({ "scenario": "passes", "passed": true }),
                serde_json::json!({ "scenario": "fails", "start": true }),
                serde_json::json!({ "scenario": "fails", "passed": false }),
            ]
        );
    }

    // A log left by an earlier run would list removed scenarios; emptying it on every line would keep
    // only the last.
    #[test]
    fn a_run_empties_the_log_once() {
        let dir = TempDir::new("stale-log");
        std::fs::write(dir.0.join("steps.jsonl"), "{\"scenario\":\"removed\"}\n")
            .expect("a stale log");
        log_line(&dir.0, &serde_json::json!({ "scenario": "first" }));
        log_line(&dir.0, &serde_json::json!({ "scenario": "second" }));
        assert_eq!(
            logged(&dir.0),
            [
                serde_json::json!({ "scenario": "first" }),
                serde_json::json!({ "scenario": "second" }),
            ]
        );
    }
}
