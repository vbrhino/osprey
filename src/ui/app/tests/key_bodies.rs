//! The body a Redis key tab draws for the type of its key: the value of a string, the ranking of
//! a sorted set, and the members of a set narrowed where they are.

use super::*;
use crate::kv::protocol::KeyCursor;
use crate::ui::app::view::HIDE_VALUE;
use crate::ui::key_view::NARROW;
use crate::ui::theme;

use super::redis::{answer_first_scan, open_redis, redis_profile};

/// Opens the key tab of `key`, of the kind the scan reported for it, and returns the id the read
/// that opened it runs under.
fn open_key(
    app: &mut App,
    profile_id: i64,
    sent: &Receiver<KvCommand>,
    events: &Sender<Event>,
    key: &str,
    kind: &str,
) -> u64 {
    answer_first_scan(app, sent, events, key, kind);
    app.apply_tree_action(TreeAction::Tree {
        profile_id,
        ask: TreeAsk::Keys(KeyTreeAction::Open(key.to_owned())),
    });
    link(app).session.query_id
}

/// The last `ReadKey` the app sent: its key, its type, where the page starts and what it narrows
/// to.
fn sent_read(sent: &Receiver<KvCommand>) -> (String, String, KeyCursor, String) {
    let reads: Vec<(String, String, KeyCursor, String)> = sent
        .try_iter()
        .filter_map(|command| match command {
            KvCommand::ReadKey {
                key,
                kind,
                from,
                filter,
                ..
            } => Some((key, kind, from, filter)),
            _ => None,
        })
        .collect();
    reads
        .into_iter()
        .next_back()
        .expect("the app sent no key read")
}

/// A result set of `columns` holding `cells`, row by row.
fn table(columns: &[(&str, &str)], cells: &[&str]) -> ResultSet {
    let mut set = ResultSet::new(
        columns
            .iter()
            .map(|(name, type_name)| ColumnMeta {
                name: (*name).to_owned(),
                type_name: (*type_name).to_owned(),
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
    set
}

/// The set a string read gives: one `value` column, one row.
fn string_set(value: &str) -> ResultSet {
    table(&[("value", "")], &[value])
}

/// The set a `ZRANGE … WITHSCORES` read gives: `member` and `score`, one row per member.
fn ranking(rows: &[(&str, &str)]) -> ResultSet {
    let mut cells = Vec::new();
    for (member, score) in rows {
        cells.push(*member);
        cells.push(*score);
    }
    table(&[("member", ""), ("score", "float")], &cells)
}

/// The set a scan of a set gives: one `member` column, one row per member.
fn member_set(members: &[&str]) -> ResultSet {
    table(&[("member", "")], members)
}

/// Ships one page of a key read the way the Redis thread does: the set of its rows, how many
/// entries of the key they are, what the key holds and where the next page starts.
fn ship(
    events: &Sender<Event>,
    query_id: u64,
    set: ResultSet,
    entries: u64,
    total: Option<u64>,
    next: Option<KeyCursor>,
) {
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: set.columns().to_vec(),
        })
        .expect("the set opens");
    let rows = set.row_count() as u64;
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: set,
        })
        .expect("the page arrives");
    events
        .send(Event::KeyPage {
            query_id,
            entries,
            total,
            next,
        })
        .expect("the paging arrives");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::ZERO,
            total_rows: rows,
        })
        .expect("the read ends");
}

/// The widths of the score bars the results area painted, in the order it painted them.
fn score_bars(pane: impl FnMut(&mut egui::Ui)) -> Vec<f32> {
    let fill = theme::tone_color(theme::Tone::Number);
    shapes(pane)
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect.width()),
            _ => None,
        })
        .collect()
}

/// Types `text` into whatever box has the keyboard.
fn typed(text: &str) -> Vec<egui::Event> {
    text.chars()
        .map(|letter| egui::Event::Text(letter.to_string()))
        .collect()
}

/// A press of `key`.
fn press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

// A string is one value, not a table: a grid around it puts a column header and a row number over
// a single word, and the value pane beside the grid repeats what the body already shows whole.
#[test]
fn a_string_key_shows_its_value_with_no_grid_and_no_pane() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(
        &mut app,
        7,
        &sent,
        &events,
        "shop:config:feature:dark",
        "string",
    );
    ship(
        &events,
        query_id,
        string_set("on"),
        2,
        Some(2),
        None::<KeyCursor>,
    );
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn.iter().any(|text| text == "on"),
        "the value fills the body: {drawn:?}"
    );
    for gone in ["value", HIDE_VALUE] {
        assert!(
            !drawn.iter().any(|text| text == gone),
            "{gone} stands over the value of a string: {drawn:?}"
        );
    }
}

// The ranking is what a sorted set is: a grid of member and score cells says which member has
// which score but not which one leads, and without a bar the distance between two scores is
// numbers to compare by hand.
#[test]
fn a_zset_key_draws_its_ranking_with_a_bar_of_every_score() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:leaderboard", "zset");
    ship(
        &events,
        query_id,
        ranking(&[("Klant 12", "980"), ("Klant 48", "512")]),
        2,
        Some(2),
        None,
    );
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    for wanted in ["Klant 12", "Klant 48", "980", "512", "1", "2"] {
        assert!(
            drawn.iter().any(|text| text == wanted),
            "{wanted} is not in the ranking: {drawn:?}"
        );
    }
    let bars = score_bars(|ui| app.show_results(ui));
    assert_eq!(bars.len(), 2, "every member gets a bar: {bars:?}");
    assert!(
        bars[0] > bars[1] * 1.7,
        "980 fills about twice what 512 fills: {bars:?}"
    );

    // a hash of the same two columns is fields and values, not a ranking
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:customer:1", "hash");
    ship(
        &events,
        query_id,
        ranking(&[("name", "Klant 1"), ("city", "Antwerpen")]),
        2,
        Some(2),
        None,
    );
    app.drain_events();
    assert!(
        score_bars(|ui| app.show_results(ui)).is_empty(),
        "a hash is not a ranking"
    );
}

// The members of a set are narrowed where they are: filtering the members on screen locally misses
// the ones the scan only reaches on a later page, so the box sends its glob with a read that starts
// the key over — and the count the status line divides by stays the count of the whole key.
#[test]
fn narrowing_a_set_asks_the_server_for_the_matching_members() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:sessions", "set");
    ship(
        &events,
        query_id,
        member_set(&["sess-a1f3", "sess-b2e4", "sess-c3d5"]),
        3,
        Some(5_000),
        Some(KeyCursor::Scan(17)),
    );
    app.drain_events();

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let box_at = text_center(&ctx, |ui| app.show_results(ui), NARROW);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(box_at));
    frame_of(|ui| app.show_results(ui), &ctx, typed("sess-a*"));
    frame_of(
        |ui| app.show_results(ui),
        &ctx,
        vec![press(egui::Key::Enter)],
    );

    let (key, kind, from, filter) = sent_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str(), filter.as_str()),
        ("shop:sessions", "set", "sess-a*"),
        "the glob goes to the server with the read"
    );
    assert_eq!(from, KeyCursor::Start, "a narrowed read starts over");

    ship(
        &events,
        link(&app).session.query_id,
        member_set(&["sess-a1f3"]),
        1,
        Some(5_000),
        Some(KeyCursor::Scan(17)),
    );
    app.drain_events();

    assert!(
        status_says(&mut app, "1 of 5000 matching sess-a*"),
        "the status line says what the count is of: {:?}",
        texts(|ui| app.show_status(ui))
    );
}

// A key of another type has no members to narrow: a box over a hash would type a glob into a read
// that never asks the server for it.
#[test]
fn a_key_that_is_not_a_set_offers_no_member_box() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:customer:1", "hash");
    ship(
        &events,
        query_id,
        table(&[("field", ""), ("value", "")], &["name", "Klant 1"]),
        1,
        Some(1),
        None,
    );
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        !drawn.iter().any(|text| text == NARROW),
        "a hash body offers no member box: {drawn:?}"
    );
}
