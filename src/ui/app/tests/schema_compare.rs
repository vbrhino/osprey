use super::*;
use crate::db::catalog::SchemaObject;
use crate::ui::schema_compare::COMPARE;

/// Id of the second connection of the tests: the one on screen, "shop".
const SHOP: i64 = 98;

fn proc(name: &str) -> SchemaObject {
    SchemaObject {
        schema: "dbo".to_owned(),
        name: name.to_owned(),
        kind: ObjectKind::Procedure,
        text: "SELECT 1".to_owned(),
    }
}

/// One frame of the window with `events`: every text it drew and where.
fn frame(
    app: &mut App,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> Vec<(String, egui::Pos2)> {
    let output = ctx.run_ui(window_input(events), |ui| app.show_schema_compare(ui.ctx()));
    let texts = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                clipped.shape.visual_bounding_rect().center(),
            )),
            _ => None,
        })
        .collect();
    output.drop_without_applying_deltas();
    texts
}

fn names(drawn: &[(String, egui::Pos2)]) -> Vec<&str> {
    drawn.iter().map(|(text, _)| text.as_str()).collect()
}

/// Clicks the lowest text `wanted` on screen and lets the frame after it settle.
fn click_lowest(app: &mut App, ctx: &egui::Context, wanted: &str) {
    let drawn = frame(app, ctx, Vec::new());
    let at = drawn
        .iter()
        .filter(|(text, _)| text == wanted)
        .map(|(_, at)| *at)
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap_or_else(|| panic!("{wanted} is not on screen: {:?}", names(&drawn)));
    frame(app, ctx, click_in(at));
    frame(app, ctx, Vec::new());
}

/// Two open connections, "seed" (database `tst`) and "shop" (database `acc`, on screen), with the
/// compare window open and its right side moved over to "seed".
fn compare_shop_with_seed() -> (App, egui::Context, WorkerEnds, WorkerEnds) {
    let (mut app, workers) = app_on_test_workers();
    let seed = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, false),
        "tst",
    );
    let shop = connect(
        &mut app,
        &workers,
        profile(Some(SHOP), "", "shop", Environment::Test, false),
        "acc",
    );
    seed.0.try_iter().for_each(drop);
    shop.0.try_iter().for_each(drop);
    let ctx = egui::Context::default();
    app.open_schema_compare();
    frame(&mut app, &ctx, Vec::new());
    click_lowest(&mut app, &ctx, "shop");
    click_lowest(&mut app, &ctx, "seed");
    (app, ctx, seed, shop)
}

fn reads(sent: &Receiver<Command>) -> Vec<(u64, String)> {
    sent.try_iter()
        .filter_map(|command| match command {
            Command::ReadSchema {
                request_id,
                database,
            } => Some((request_id, database)),
            _ => None,
        })
        .collect()
}

/// Frames until the window draws `wanted`.
fn until_shown(app: &mut App, ctx: &egui::Context, wanted: &str) -> Vec<String> {
    let started = Instant::now();
    loop {
        let drawn = frame(app, ctx, Vec::new());
        let texts: Vec<String> = drawn.into_iter().map(|(text, _)| text).collect();
        if texts.iter().any(|text| text == wanted) || started.elapsed() > Duration::from_secs(5) {
            return texts;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

// The story is TST against ACC: each side's read must go to its own connection and each answer
// must land on the side that asked. A proc only the left holds must carry the left mark; sending
// both reads to the connection on screen, or swapping the answers, shows `▶` or no list at all.
#[test]
fn each_side_is_read_on_its_own_connection() {
    let (mut app, ctx, seed, shop) = compare_shop_with_seed();

    click_lowest(&mut app, &ctx, COMPARE);

    let (on_shop, on_seed) = (reads(&shop.0), reads(&seed.0));
    assert_eq!(on_shop.len(), 1, "{on_shop:?}");
    assert_eq!(on_seed.len(), 1, "{on_seed:?}");
    assert_eq!(on_shop[0].1, "acc");
    shop.1
        .send(Event::Schema {
            request_id: on_shop[0].0,
            objects: vec![proc("OnlyOnShop")],
        })
        .unwrap();
    seed.1
        .send(Event::Schema {
            request_id: on_seed[0].0,
            objects: Vec::new(),
        })
        .unwrap();
    app.drain_events();

    let shown = until_shown(&mut app, &ctx, "◀ dbo.OnlyOnShop (procedure)");
    assert!(
        shown
            .iter()
            .any(|text| text == "◀ dbo.OnlyOnShop (procedure)"),
        "{shown:?}"
    );
}

// A side whose connection closed after it was picked must say so; otherwise the window waits on
// "Reading right…" for an answer no thread will send.
#[test]
fn a_side_whose_connection_closed_says_it_is_not_connected() {
    let (mut app, ctx, _seed, shop) = compare_shop_with_seed();
    app.disconnect_link(STORED_PROFILE);

    click_lowest(&mut app, &ctx, COMPARE);

    assert_eq!(reads(&shop.0).len(), 1);
    let shown = until_shown(&mut app, &ctx, "Reading right failed: not connected");
    assert!(
        shown
            .iter()
            .any(|text| text == "Reading right failed: not connected"),
        "{shown:?}"
    );
}

// A failed read must be told in the window, or the user waits on a comparison that never comes.
#[test]
fn a_failed_read_is_told_in_the_window() {
    let (mut app, ctx, _seed, shop) = compare_shop_with_seed();
    click_lowest(&mut app, &ctx, COMPARE);
    let asked = reads(&shop.0);

    shop.1
        .send(Event::SchemaFailed {
            request_id: asked[0].0,
            message: "permission denied".to_owned(),
        })
        .unwrap();
    app.drain_events();

    let shown = until_shown(&mut app, &ctx, "Reading left failed: permission denied");
    assert!(
        shown
            .iter()
            .any(|text| text == "Reading left failed: permission denied"),
        "{shown:?}"
    );
}
