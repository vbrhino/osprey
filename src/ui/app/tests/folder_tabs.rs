//! A folder of hashes opened as one table: the menu that opens it, the read it sends, and the key a
//! row leads to.

use super::*;
use crate::kv::reply::FOLDER_KEYS;

use super::redis::{command_kind, open_redis, redis_profile};

/// Answers the key tree's first scan with `keys`, so the tree lists the folder a test opens.
fn answer_scan(app: &mut App, sent: &Receiver<KvCommand>, events: &Sender<Event>, keys: &[Item]) {
    frame(app, &egui::Context::default(), Vec::new());
    match sent
        .try_iter()
        .find(|command| matches!(command, KvCommand::Scan { .. }))
    {
        Some(KvCommand::Scan { request_id, .. }) => events
            .send(Event::KeysScanned {
                request_id,
                prefix: String::new(),
                keys: keys.to_vec(),
                complete: true,
            })
            .expect("the scan answer"),
        other => panic!(
            "the key tree asks for a scan, not for {}",
            other.map_or("nothing", |command| command_kind(&command))
        ),
    };
    app.drain_events();
}

/// `count` hashes under `prefix`, named so that the order they are scanned in is not key order.
fn hashes(prefix: &str, count: usize) -> Vec<Item> {
    (0..count)
        .rev()
        .map(|n| Item {
            name: format!("{prefix}{n}"),
            detail: "hash".to_owned(),
        })
        .collect()
}

/// The keys of the `FolderTable` the app sent, last one first; empty when it sent none.
fn sent_folder(sent: &Receiver<KvCommand>) -> Vec<String> {
    let mut reads: Vec<Vec<String>> = sent
        .try_iter()
        .filter_map(|command| match command {
            KvCommand::FolderTable { keys, .. } => Some(keys),
            _ => None,
        })
        .collect();
    reads.pop().unwrap_or_default()
}

/// The last `ReadKey` the app sent: its key and the kind it read it as.
fn sent_read(sent: &Receiver<KvCommand>) -> (String, String) {
    let mut reads: Vec<(String, String)> = sent
        .try_iter()
        .filter_map(|command| match command {
            KvCommand::ReadKey { key, kind, .. } => Some((key, kind)),
            _ => None,
        })
        .collect();
    reads.pop().expect("the app sent no key read")
}

/// `Open as table` on `prefix`: the menu entry the key tree answered with, applied to the app.
fn open_folder(
    app: &mut App,
    profile_id: i64,
    sent: &Receiver<KvCommand>,
    events: &Sender<Event>,
    keys: &[Item],
    prefix: &str,
) {
    answer_scan(app, sent, events, keys);
    app.apply_tree_action(TreeAction::Tree {
        profile_id,
        ask: TreeAsk::Keys(KeyTreeAction::OpenTable(prefix.to_owned())),
    });
}

/// Ships the one set of a folder read the way the Redis thread does, under `query_id`.
fn ship_table(events: &Sender<Event>, query_id: u64, columns: &[&str], cells: &[&str]) {
    let mut set = ResultSet::new(
        columns
            .iter()
            .map(|name| ColumnMeta {
                name: (*name).to_owned(),
                type_name: String::new(),
            })
            .collect(),
    );
    for text in cells {
        set.push_cell(|out| {
            out.push_str(text);
            true
        })
        .unwrap();
    }
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: set.columns().to_vec(),
        })
        .expect("the set opens");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: set,
        })
        .expect("the table arrives");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::ZERO,
            total_rows: cells.len() as u64 / columns.len() as u64,
        })
        .expect("the read ends");
}

/// Clicks the button or cell drawn as `wanted` in the results area.
fn click(app: &mut App, wanted: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
}

// The folder table reads the keys of its own folder, in key order, once: keys of a neighbour folder
// or the order the scan happened to return them in make a table the user cannot read against the
// tree it came from.
#[test]
fn open_as_table_reads_the_folder_keys_in_key_order_under_a_tab_of_its_own() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let keys = [
        Item {
            name: "shop:customer:3".to_owned(),
            detail: "hash".to_owned(),
        },
        Item {
            name: "shop:customer:1".to_owned(),
            detail: "hash".to_owned(),
        },
        Item {
            name: "shop:customer:2".to_owned(),
            detail: "hash".to_owned(),
        },
        Item {
            name: "shop:cart:7".to_owned(),
            detail: "hash".to_owned(),
        },
    ];

    open_folder(&mut app, 7, &sent, &events, &keys, "shop:customer:");

    assert_eq!(
        sent_folder(&sent),
        ["shop:customer:1", "shop:customer:2", "shop:customer:3"],
        "the folder's own keys, in key order"
    );
    let tab = app.tabs.active();
    assert_eq!(
        tab.title, "shop:customer",
        "the tab is named for its folder"
    );
    assert_eq!(tab.folder_tab().unwrap().prefix, "shop:customer:");
    assert!(
        status_says(&mut app, "3 of 3 keys"),
        "the status line counts the folder, not the keys of the connection"
    );
}

// A folder bigger than the table is read to its limit and says so: reading every key of a folder of
// fifty thousand hashes is the unbounded read the key tree exists to avoid, and a status line that
// stays quiet about the cut reads as a complete table.
#[test]
fn a_folder_larger_than_the_table_is_read_to_its_limit_and_says_so() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let keys = hashes("shop:customer:", 450);

    open_folder(&mut app, 7, &sent, &events, &keys, "shop:customer:");

    let read = sent_folder(&sent);
    assert_eq!(read.len(), FOLDER_KEYS, "the table reads at most its limit");
    assert_eq!(
        read.first().map(String::as_str),
        Some("shop:customer:0"),
        "and it reads the first of them in key order"
    );
    assert!(
        status_says(&mut app, &format!("{FOLDER_KEYS} of 450 keys")),
        "the status line says the table is a part of the folder"
    );
}

// the column that leads to a key belongs to the folder table: a run whose reply happens to carry a
// column named `key` is a column of text, and a click in it selects a cell as in any other grid.
#[test]
fn a_key_column_in_a_run_that_is_not_a_folder_table_leads_nowhere() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    app.run("HGETALL shop:customer:1".to_owned());
    let query_id = link(&app).session.query_id;
    ship_table(
        &events,
        query_id,
        &["key", "name"],
        &["shop:customer:1", "Klant 1"],
    );
    app.drain_events();

    click(&mut app, "shop:customer:1");

    assert!(
        sent.try_iter()
            .all(|command| !matches!(command, KvCommand::ReadKey { .. })),
        "a column named key in a run is not a column of links"
    );
}

// A row of the folder table names a key: clicking its key cell opens that key's own tab, or the
// table is a dead end and every value in it has to be read off the grid.
#[test]
fn clicking_a_rows_key_in_the_folder_table_opens_that_key() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let keys = hashes("shop:customer:", 2);
    open_folder(&mut app, 7, &sent, &events, &keys, "shop:customer:");
    let query_id = link(&app).session.query_id;
    ship_table(
        &events,
        query_id,
        &["key", "name", "city"],
        &[
            "shop:customer:0",
            "Klant 1",
            "Antwerpen",
            "shop:customer:1",
            "Klant 2",
            "Gent",
        ],
    );
    app.drain_events();

    click(&mut app, "shop:customer:1");

    let (key, kind) = sent_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str()),
        ("shop:customer:1", "hash"),
        "the clicked row opens its own key tab"
    );
}
