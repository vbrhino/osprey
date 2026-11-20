//! What the frames of an app take from the heap: the app hands its open connections to its trees
//! and to its bar without copying anything of them.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use super::*;

/// Connections the app holds open in the narrower of the measured apps.
const LINKS: usize = 20;

/// Connections the wider app holds open on top of those.
const EXTRA: usize = 2;

/// Frames drawn before a count starts: the first frames of a window fill caches that later frames do
/// not touch again, and a tree asks once for the databases it lists afterwards.
const WARM_UP: usize = 6;

/// Frames a count covers.
const FRAMES: usize = 10;

/// The database every connection of the measured apps runs its queries in.
const MASTER: &str = "master";

/// Blocks one connection row of the connections panel may take over `FRAMES` frames: it costs 420
/// today — its pill, its kind glyph, the plugs and the row's own state — and a copy of what its
/// connection holds, the database it runs in say, would cost ten more.
const ROW_BLOCKS: usize = 425;

/// Blocks the bar of an open connection may take over `FRAMES` frames: it costs 700 today — its pill,
/// its health widget, the labels and buttons it lays out — and a copy of the server line or of the
/// database it names would cost ten more.
const BAR_BLOCKS: usize = 705;

/// Tables the measured tree lists: a query of two letters hits every one of them.
const LOADED: usize = 10_000;

/// Blocks the panel may take over `FRAMES` frames for drawing a speed search over `LOADED` listed
/// tables, against the same list without one: its overlay and the row it lights cost 190 today. A
/// frame that ranked its hits again, or rebuilt them to draw them, would pay a block for every one
/// of the ten thousand it hits.
const SEARCH_BLOCKS: usize = 400;

/// The allocator of the test binary: the system allocator, counting the blocks it hands out on the
/// thread it runs on.
struct Counted;

thread_local! {
    /// Blocks handed out on this thread since the count was last started.
    static BLOCKS: Cell<usize> = const { Cell::new(0) };
}

/// Starts a count on this thread.
fn start() {
    BLOCKS.with(|count| count.set(0));
}

/// The blocks this thread took from the heap since the count started.
fn taken() -> usize {
    BLOCKS.with(|count| count.get())
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BLOCKS.with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

/// What the test keeps of a connection thread: the commands the app sends it and the way to answer
/// on its behalf. Kept, because a channel the test drops reads as a thread that ended.
type Ends = (Receiver<Command>, Sender<Event>);

/// The app of a measured frame: `listed` saved connections the panel lists, `hidden` more saved
/// connections its filter keeps out of the panel, and a link open on every one of them, each running
/// its queries in `master`. No profile has a folder, so the bar names it without putting two names
/// together. The tab on screen is bound to the first listed connection, so the bar of an open
/// connection is drawn in every frame.
fn app_with_links(listed: usize, hidden: usize) -> (App, Vec<Ends>) {
    let store = Store::open_in_memory().expect("in memory store");
    let mut names = Vec::with_capacity(listed + hidden);
    for at in 0..listed {
        names.push(format!("Seed {at:02}"));
    }
    for at in 0..hidden {
        names.push(format!("Hidden {at:02}"));
    }
    let ids: Vec<i64> = names
        .iter()
        .map(|name| {
            store
                .save_profile(&profile(None, "", name, Environment::Test, false))
                .expect("a saved connection")
        })
        .collect();

    let (mut app, _workers) = app_on_workers(Some(store), None);
    // The two apps' panels draw the same rows when the extra connections are the hidden ones, and
    // `EXTRA` rows more when every connection is listed.
    app.tree_filter = "Seed".to_owned();
    let mut ends = Vec::with_capacity(ids.len());
    for (name, id) in names.iter().zip(&ids) {
        let (commands, sent) = mpsc::channel();
        let (answer, events) = mpsc::channel();
        ends.push((sent, answer));
        let mut link = new_link(
            WorkerHandle {
                commands,
                events,
                cancel: Arc::new(AtomicBool::new(false)),
                allowance: Arc::new(AtomicU64::new(u64::MAX)),
            },
            profile(Some(*id), "", name, Environment::Test, false),
        );
        link.session.server = Some(SERVER.to_owned());
        link.session.context = Some(test_key(MASTER));
        app.links.push(link);
    }
    app.tabs.active().profile_id = Some(ids[0]);
    (app, ends)
}

/// A context of its own for one measured app, with the fonts the app draws its icons with.
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    ctx
}

/// The blocks one frame of `app` takes from the heap, after the caches of its first frames are full.
fn blocks_in_frames(app: App) -> usize {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_context_setup(theme::install)
        // the bar's database combo carries no name of its own; that is no part of this card
        .with_accessibility_check(false)
        .build_eframe(|_| app);
    harness.run_steps(WARM_UP);
    start();
    harness.run_steps(FRAMES);
    taken()
}

/// The blocks drawing `pane` for `app` takes over `FRAMES` frames, once its caches are full.
fn blocks_in_pane(
    app: &mut App,
    ctx: &egui::Context,
    pane: impl Fn(&mut App, &mut egui::Ui),
) -> usize {
    let frame = |app: &mut App| {
        ctx.run_ui(window_input(Vec::new()), |ui| pane(app, ui))
            .drop_without_applying_deltas();
    };
    for _ in 0..WARM_UP {
        frame(app);
    }
    start();
    for _ in 0..FRAMES {
        frame(app);
    }
    taken()
}

// a frame that copies the database of every open connection into a list for the trees, or the name
// of every one of them into a window it never shows, costs the user for every connection they have
// open: an app holding {EXTRA} more connections may not take one block more from the heap.
#[test]
fn a_frame_copies_nothing_of_the_connections_it_holds_open() {
    let (narrow, narrow_ends) = app_with_links(LINKS, 0);
    let (wide, wide_ends) = app_with_links(LINKS, EXTRA);

    let narrow = blocks_in_frames(narrow);
    let wide = blocks_in_frames(wide);
    drop((narrow_ends, wide_ends));

    assert_eq!(
        wide,
        narrow,
        "{EXTRA} more open connections cost {} blocks over {FRAMES} frames",
        wide as i64 - narrow as i64
    );
}

// a tree row that takes a copy of what its own connection holds — the database it runs in, as the
// frame did before — costs the panel a block for every row it lays out: {EXTRA} rows more may not
// take more than the blocks a row costs today.
#[test]
fn the_panel_takes_no_block_per_connection_row_it_draws() {
    let (mut narrow, narrow_ends) = app_with_links(LINKS, 0);
    let (mut wide, wide_ends) = app_with_links(LINKS + EXTRA, 0);

    let narrow = blocks_in_pane(&mut narrow, &context(), |app, ui| app.show_panels(ui));
    let wide = blocks_in_pane(&mut wide, &context(), |app, ui| app.show_panels(ui));
    drop((narrow_ends, wide_ends));

    assert!(
        wide - narrow <= EXTRA * ROW_BLOCKS,
        "{EXTRA} more rows take {} blocks over {FRAMES} frames, over the pinned {} a row",
        wide - narrow,
        ROW_BLOCKS
    );
}

// a frame that only draws a speed search ranks nothing: with {LOADED} listed tables the search costs
// the panel its overlay and the row it lights, not a copy of every hit. Both counts draw the same
// rows under the same pinned headers, so what is left is the search itself.
#[test]
fn a_frame_drawing_the_tree_search_costs_nothing_per_object_it_hit() {
    let (mut app, ends) = app_with_links(1, 0);
    list_tables(&mut app);
    let ctx = context();
    let frame = |app: &mut App, events: Vec<egui::Event>| {
        ctx.run_ui(window_input(events), |ui| app.show_panels(ui))
            .drop_without_applying_deltas();
    };
    let count = |app: &mut App, warm_up: usize| {
        for _ in 0..warm_up {
            frame(app, Vec::new());
        }
        start();
        for _ in 0..FRAMES {
            frame(app, Vec::new());
        }
        taken()
    };

    // the tree opened down to its tables, and tree-active from a click on one of them: what the
    // search is measured against draws the same rows
    for wanted in [MASTER, "dbo"] {
        let at = text_center(&ctx, |ui| app.show_panels(ui), wanted);
        frame(&mut app, press_and_release(at));
        // a branch opens over a few frames: the next row to click is only drawn once it is
        for _ in 0..8 {
            frame(&mut app, Vec::new());
        }
    }
    let row = text_center(&ctx, |ui| app.show_panels(ui), "t0000");
    frame(&mut app, press_and_release(row));
    frame(&mut app, typed("t1"));
    let search = count(&mut app, 40);
    // the search ends and the tree keeps the rows it jumped to: what is counted next is the same
    // list without the search over it
    frame(&mut app, vec![esc()]);
    let idle = count(&mut app, WARM_UP);
    drop(ends);
    assert!(
        search - idle <= SEARCH_BLOCKS,
        "a speed search over {LOADED} listed tables costs {} blocks over {FRAMES} frames, over the \
         pinned {SEARCH_BLOCKS}",
        search - idle
    );
}

/// The object tree of the first open connection, listed down to `LOADED` tables of one schema: what
/// the measured search ranks over.
fn list_tables(app: &mut App) {
    let explorer = app.links[0]
        .tree
        .explorer_mut()
        .expect("a connection browsing objects");
    let Some(Command::Explore { request_id, node }) = explorer.request(Node::Databases) else {
        panic!("the tree asks for its databases");
    };
    assert!(explorer.apply(&Event::Explored {
        request_id,
        node,
        items: vec![Item {
            name: MASTER.to_owned(),
            detail: String::new(),
        }],
    }));
    let Some(Command::Explore {
        request_id,
        node: _,
    }) = explorer.request(Node::Contents {
        database: MASTER.to_owned(),
    })
    else {
        panic!("the tree asks what its database holds");
    };
    assert!(
        explorer.apply(&Event::Contents {
            request_id,
            database: MASTER.to_owned(),
            objects: (0..LOADED)
                .map(|at| DbObject {
                    schema: "dbo".to_owned(),
                    name: format!("t{at:04}"),
                    kind: ObjectKind::Table,
                    rows: None,
                })
                .collect(),
        })
    );
}

/// The keys of `text`, as a keyboard sends them.
fn typed(text: &str) -> Vec<egui::Event> {
    text.chars()
        .map(|letter| egui::Event::Text(letter.to_string()))
        .collect()
}

// a bar that takes the server line or the database of its connection by copy rather than by borrow
// pays for it in every frame: the bar of an open connection stays within the blocks its pill, its
// health widget and its buttons cost today.
#[test]
fn the_bar_takes_no_block_for_the_connection_it_names() {
    let (mut app, ends) = app_with_links(1, 0);

    let got = blocks_in_pane(&mut app, &context(), |app, ui| app.show_connection(ui));
    drop(ends);

    assert!(
        got <= BAR_BLOCKS,
        "the bar of an open connection takes {got} blocks over {FRAMES} frames, over the pinned \
         {BAR_BLOCKS}"
    );
}
