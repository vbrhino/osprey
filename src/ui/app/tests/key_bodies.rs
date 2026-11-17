//! The body a Redis key tab draws for the type of its key: the value of a string, the ranking of
//! a sorted set, and the members of a set narrowed where they are.

use super::*;
use crate::kv::protocol::{KeyCursor, KeyHeader, StreamConsumer, StreamGroup, Ttl};
use crate::ui::app::view::{HIDE_VALUE, LOAD_MORE};
use crate::ui::key_view;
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
    ship_more(events, query_id, set, entries, total, next);
}

/// Ships a page that continues the set on screen: only the read that starts a key opens a set, so a
/// later page brings its rows and its paging and no columns of its own.
fn ship_more(
    events: &Sender<Event>,
    query_id: u64,
    set: ResultSet,
    entries: u64,
    total: Option<u64>,
    next: Option<KeyCursor>,
) {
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

/// Clicks the button drawn as `wanted` in the results area.
fn click(app: &mut App, wanted: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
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

/// A press of `key` held with `modifiers`.
fn press_with(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// Opens the row filter with Ctrl+F.
fn ctrl_f() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }
}

/// Types `text` into the row filter and waits for the filter thread to answer.
fn filter_rows(app: &mut App, ctx: &egui::Context, text: &str) {
    frame_of(|ui| app.show_results(ui), ctx, vec![ctrl_f()]);
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    frame_of(
        |ui| app.show_results(ui),
        ctx,
        vec![egui::Event::Text(text.to_owned())],
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        app.drain_filters();
        frame_of(|ui| app.show_results(ui), ctx, Vec::new());
        if app.filtering.is_none() && app.filter_wait.is_none() {
            return;
        }
        if Instant::now() >= deadline {
            panic!("the filter thread never answered");
        }
        std::thread::sleep(Duration::from_millis(10));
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
    let top = drawn
        .iter()
        .position(|text| text == "Klant 12")
        .expect("the member with the highest score");
    let runner_up = drawn
        .iter()
        .position(|text| text == "Klant 48")
        .expect("the member behind it");
    assert!(
        top < runner_up,
        "the ranking starts at its highest score: {drawn:?}"
    );
    assert!(
        (bars[0] - key_view::BAR_WIDTH).abs() < 1.0,
        "the highest score of the page fills the bar: {bars:?}"
    );
    assert!(
        (bars[1] / bars[0] - 0.5).abs() < 0.05,
        "512 is half of 980, so its bar is half of the top bar: {bars:?}"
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

// A member picked in the ranking is the member the pane shows: the ranking draws the rows the
// filter kept, and a pane reading the row of the set behind the display row shows the value of a
// member that is not even on screen.
#[test]
fn a_picked_member_of_the_ranking_shows_its_own_value() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:leaderboard", "zset");
    ship(
        &events,
        query_id,
        ranking(&[("Klant 12", "980"), ("Klant 48", "512"), ("Klant 7", "120")]),
        3,
        Some(3),
        None,
    );
    app.drain_events();

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    filter_rows(&mut app, &ctx, "48");
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn.iter().any(|text| text == "Klant 48") && !drawn.iter().any(|text| text == "Klant 12"),
        "the filter keeps one member of the ranking: {drawn:?}"
    );

    let member = text_center(&ctx, |ui| app.show_results(ui), "Klant 48");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(member));
    let drawn = texts(|ui| app.show_results(ui));
    assert_eq!(
        drawn.iter().filter(|text| *text == "Klant 48").count(),
        2,
        "the member is drawn in the ranking and again in the pane: {drawn:?}"
    );
    assert!(
        !drawn.iter().any(|text| text == "Klant 12"),
        "the pane shows the value of another member: {drawn:?}"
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

// A page asked for while the members are narrowed continues the narrowing: a `Load more` that
// dropped the glob appends unfiltered members under the ones the user narrowed to, and one that
// forgot the cursor reads the first page again.
#[test]
fn loading_more_of_a_narrowed_set_keeps_the_glob_and_the_cursor() {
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
    ship(
        &events,
        link(&app).session.query_id,
        member_set(&["sess-a1f3"]),
        1,
        Some(5_000),
        Some(KeyCursor::Scan(41)),
    );
    app.drain_events();

    click(&mut app, LOAD_MORE);
    let (key, kind, from, filter) = sent_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str(), filter.as_str()),
        ("shop:sessions", "set", "sess-a*"),
        "the next page is narrowed like the one before it"
    );
    assert_eq!(
        from,
        KeyCursor::Scan(41),
        "the next page continues from the cursor the narrowed page left"
    );
}

// Emptying the box asks the server for the members again: a glob that stuck after the user typed it
// away keeps the key narrowed to nothing they asked for.
#[test]
fn emptying_the_member_box_reads_the_whole_key_again() {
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
    ship(
        &events,
        link(&app).session.query_id,
        member_set(&["sess-a1f3"]),
        1,
        Some(5_000),
        Some(KeyCursor::Scan(17)),
    );
    app.drain_events();

    let box_at = text_center(&ctx, |ui| app.show_results(ui), "sess-a*");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(box_at));
    // the way the app clears a box of its own: select all, delete, Enter.
    frame_of(
        |ui| app.show_results(ui),
        &ctx,
        vec![
            press_with(egui::Key::A, egui::Modifiers::COMMAND),
            press(egui::Key::Backspace),
            press(egui::Key::Enter),
        ],
    );

    let (_, _, from, filter) = sent_read(&sent);
    assert_eq!(filter, "", "an emptied box asks for every member again");
    assert_eq!(from, KeyCursor::Start, "and starts the key over");

    ship(
        &events,
        link(&app).session.query_id,
        member_set(&["sess-a1f3", "sess-b2e4", "sess-c3d5"]),
        3,
        Some(5_000),
        Some(KeyCursor::Scan(17)),
    );
    app.drain_events();
    assert!(
        status_says(&mut app, "3 of 5000"),
        "the status line stops claiming a filter: {:?}",
        texts(|ui| app.show_status(ui))
    );
}

// A pinned set is a snapshot of the members as they were: a box over it would narrow rows that no
// longer come from the key, and the read it starts would land in the live set instead.
#[test]
fn a_pinned_set_offers_no_member_box() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:sessions", "set");
    ship(
        &events,
        query_id,
        member_set(&["sess-a1f3", "sess-b2e4"]),
        2,
        Some(2),
        None::<KeyCursor>,
    );
    app.drain_events();

    app.tabs.pin(0);
    // the results area starts a freshly seen tab at its own first set; only after that frame does
    // the pinned set stay the one on screen.
    texts(|ui| app.show_results(ui));
    app.tab = ResultsTab::Pinned(0);
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn.iter().any(|text| text == "sess-a1f3"),
        "the pinned members stay on screen: {drawn:?}"
    );
    assert!(
        !drawn.iter().any(|text| text == NARROW),
        "a pinned set offers no box to narrow it: {drawn:?}"
    );
}

/// The `KeyConsumers` the app sent to its Redis thread: the key and the group it asked about.
fn sent_consumers(sent: &Receiver<KvCommand>) -> (u64, String, String) {
    sent.try_iter()
        .find_map(|command| match command {
            KvCommand::KeyConsumers {
                request_id,
                key,
                group,
            } => Some((request_id, key, group)),
            _ => None,
        })
        .expect("the app asked for no group's readers")
}

/// What the Redis thread says about a stream key: its header, with the groups that read it.
fn stream_header(events: &Sender<Event>, query_id: u64, groups: &[StreamGroup]) {
    events
        .send(Event::KeyHeader {
            query_id,
            header: KeyHeader {
                key: "shop:events".to_owned(),
                kind: "stream".to_owned(),
                length: Some(3),
                ttl: Ttl::Never,
                memory: Some(180),
                encoding: Some("stream".to_owned()),
                groups: groups.to_vec(),
                read_at: Instant::now(),
            },
        })
        .expect("the header arrives");
}

// A stream is its entries and the groups that read them: the entries alone say what happened, not
// whether the readers keep up, and a group holding entries nobody acknowledged is a backlog the
// user cannot look into without a way to ask who reads it.
#[test]
fn a_stream_key_draws_its_timeline_and_asks_for_the_readers_of_a_group() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:events", "stream");
    stream_header(
        &events,
        query_id,
        &[StreamGroup {
            name: "billing".to_owned(),
            pending: 1,
            consumers: 2,
            lag: Some(1),
        }],
    );
    ship(
        &events,
        query_id,
        table(
            &[("time", ""), ("id", ""), ("type", ""), ("order", "")],
            &[
                "2023-11-14 22:13:20.300",
                "1700000000300-1",
                "order.shipped",
                "ORD-1003",
                "2023-11-14 22:13:20.100",
                "1700000000100-1",
                "order.created",
                "",
            ],
        ),
        2,
        Some(2),
        None::<KeyCursor>,
    );
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    for wanted in [
        "time",
        "id",
        "type",
        "order",
        "1700000000300-1",
        "order.shipped",
        "billing · 1 pending · 2 consumers · 1 lag",
    ] {
        assert!(
            drawn.iter().any(|text| text == wanted),
            "{wanted}: {drawn:?}"
        );
    }
    let newest = drawn
        .iter()
        .position(|text| text == "order.shipped")
        .expect("the newest entry");
    let oldest = drawn
        .iter()
        .position(|text| text == "order.created")
        .expect("the oldest entry");
    assert!(newest < oldest, "a timeline reads newest first: {drawn:?}");

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let pill = text_center(
        &ctx,
        |ui| app.show_results(ui),
        "billing · 1 pending · 2 consumers · 1 lag",
    );
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(pill));
    let (request_id, key, group) = sent_consumers(&sent);
    assert_eq!(
        (key.as_str(), group.as_str()),
        ("shop:events", "billing"),
        "the pill asks who reads the group it names"
    );

    events
        .send(Event::KeyConsumers {
            request_id,
            group: "billing".to_owned(),
            consumers: vec![StreamConsumer {
                name: "worker-1".to_owned(),
                pending: 1,
                idle_ms: 92_400,
            }],
        })
        .expect("the readers arrive");
    app.drain_events();
    let drawn = texts(|ui| app.show_results(ui));
    for wanted in ["worker-1", "1m 32s"] {
        assert!(
            drawn.iter().any(|text| text == wanted),
            "{wanted}: {drawn:?}"
        );
    }
}

// A later page of a stream can hold a field the page that opened the set never had: appended under
// the columns already on screen, every cell of that page sits in the wrong column, and a row shows
// another field's value as its own.
#[test]
fn a_later_stream_page_holding_a_new_field_keeps_its_fields_in_their_columns() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:events", "stream");
    ship(
        &events,
        query_id,
        table(
            &[("time", ""), ("id", ""), ("type", "")],
            &[
                "2023-11-14 22:13:20.300",
                "1700000000300-1",
                "order.shipped",
                "2023-11-14 22:13:20.200",
                "1700000000200-1",
                "order.paid",
            ],
        ),
        2,
        Some(4),
        Some(KeyCursor::Stream("1700000000200-1".to_owned())),
    );
    app.drain_events();

    click(&mut app, LOAD_MORE);
    ship_more(
        &events,
        link(&app).session.query_id,
        table(
            &[("time", ""), ("id", ""), ("order", ""), ("type", "")],
            &[
                "2023-11-14 22:13:20.100",
                "1700000000100-1",
                "ORD-1001",
                "order.created",
            ],
        ),
        1,
        Some(4),
        None::<KeyCursor>,
    );
    app.drain_events();

    let set = app.tabs.active().sets[0].clone();
    let shown: Vec<Vec<Option<String>>> = (0..set.row_count())
        .map(|row| {
            (0..set.columns().len())
                .map(|col| set.cell(row, col).map(str::to_owned))
                .collect()
        })
        .collect();
    assert_eq!(
        set.columns()
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["time", "id", "type", "order"],
        "the set grows to the fields of both pages"
    );
    assert_eq!(
        shown,
        [
            vec![
                Some("2023-11-14 22:13:20.300".to_owned()),
                Some("1700000000300-1".to_owned()),
                Some("order.shipped".to_owned()),
                None,
            ],
            vec![
                Some("2023-11-14 22:13:20.200".to_owned()),
                Some("1700000000200-1".to_owned()),
                Some("order.paid".to_owned()),
                None,
            ],
            vec![
                Some("2023-11-14 22:13:20.100".to_owned()),
                Some("1700000000100-1".to_owned()),
                Some("order.created".to_owned()),
                Some("ORD-1001".to_owned()),
            ],
        ],
        "every page keeps its fields in the column they were named in"
    );
}
// A list reads head to tail, and its places are not its elements: an index counted from 1 hides
// that the first element has place 0, and an index as loud as the element makes a row read as two
// values.
#[test]
fn a_list_key_counts_its_elements_from_zero_in_weak_text() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "shop:cart:7", "list");
    ship(
        &events,
        query_id,
        table(
            &[("index", "int"), ("value", "")],
            &["0", "BK-001", "1", "BK-002", "2", "HL-010"],
        ),
        3,
        Some(3),
        None::<KeyCursor>,
    );
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    let head = drawn
        .iter()
        .position(|text| text == "BK-001")
        .expect("the head of the list");
    let behind = drawn
        .iter()
        .position(|text| text == "BK-002")
        .expect("the element behind the head");
    assert!(head < behind, "a list reads head to tail: {drawn:?}");

    let visuals = egui::Visuals::default();
    let painted = colored(|ui| app.show_results(ui));
    for place in ["0", "1", "2"] {
        let galleys: Vec<&(String, egui::Color32)> =
            painted.iter().filter(|(text, _)| text == place).collect();
        assert!(
            !galleys.is_empty(),
            "the place {place} is not drawn: {painted:?}"
        );
        assert!(
            galleys
                .iter()
                .all(|(_, color)| *color == visuals.weak_text_color()),
            "the place {place} is drawn as loud as the element: {painted:?}"
        );
    }
    let elements: Vec<&(String, egui::Color32)> = painted
        .iter()
        .filter(|(text, _)| text == "BK-001")
        .collect();
    assert!(
        !elements.is_empty()
            && elements
                .iter()
                .all(|(_, color)| *color == visuals.text_color()),
        "the element is drawn as a value, not as a place: {painted:?}"
    );
}
