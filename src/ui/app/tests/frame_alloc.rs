//! What the frames of an app take from the heap: the app hands its open connections to its trees
//! and to its bar without copying anything of them.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};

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

/// Blocks of its own one connection row of the panel may take over `FRAMES` frames: it costs 420
/// today — a pill, a kind glyph, the plugs and the row's own state — and a copy of what the row's
/// connection holds would cost ten more.
const ROW_BLOCKS: usize = 425;

/// Blocks of its own the bar of an open connection may take over `FRAMES` frames: what the pill,
/// the health widget and the buttons cost today, and no more. A bar that copies the server line or
/// the database of its connection instead of reading them off the link goes over it.
const BAR_BLOCKS: usize = 210;

/// The allocator of the test binary: the system allocator, counting the blocks it hands out on the
/// thread — in total, and, while a test asks for it, only those the app's own code asked for.
struct Counted;

thread_local! {
    /// Blocks handed out on this thread since the count was last read.
    static BLOCKS: Cell<usize> = const { Cell::new(0) };
    /// Whether this thread tells the app's blocks apart from egui's.
    static ATTRIBUTING: Cell<bool> = const { Cell::new(false) };
    /// Whether the count is itself taking a block for a backtrace, so it never counts that.
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    /// Blocks the app's own code took on this thread since the count was last read.
    static OURS: Cell<usize> = const { Cell::new(0) };
    /// What the app's own code took its blocks for, while a test is looking: the frame of the code
    /// that asked, and how often.
    static WHY: RefCell<std::collections::BTreeMap<String, usize>> =
        RefCell::new(std::collections::BTreeMap::new());
}

/// Whether the blocks of the app's own code are counted on this thread while `what` runs.
fn attributed<T>(what: impl FnOnce() -> T) -> T {
    ATTRIBUTING.with(|on| on.set(true));
    let out = what();
    ATTRIBUTING.with(|on| on.set(false));
    out
}

/// The code a backtrace frame names, without its generic arguments: `<alloc::vec::Vec<epaint::X>>
/// ::push` names `alloc::vec::Vec`, and a shim calling an Osprey closure names Osprey.
fn owner(line: &str) -> &str {
    let symbol = line
        .trim_start()
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .trim_start_matches(": ")
        .trim_start_matches('<');
    let end = symbol.find(['<', '(']).unwrap_or(symbol.len());
    &symbol[..end]
}

/// Whether a block came from the app's own code rather than from egui laying out a widget: the first
/// frame that names a crate is Osprey's, and not one of this test module's. The frames between —
/// the allocator, `alloc`, `core`, `hashbrown` — only carry the call.
fn asked_by_app(trace: &str) -> Option<String> {
    for line in trace.lines() {
        let owner = owner(line);
        if owner.contains("osprey::") && !owner.contains("app::tests::") {
            return Some(owner.to_owned());
        }
        if owner.contains("egui::") || owner.contains("epaint::") {
            return None;
        }
    }
    None
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BLOCKS.with(|count| count.set(count.get() + 1));
        if ATTRIBUTING.with(|on| on.get()) && !COUNTING.with(|on| on.get()) {
            COUNTING.with(|on| on.set(true));
            let trace = std::backtrace::Backtrace::force_capture().to_string();
            let ours = asked_by_app(&trace);
            if let Some(where_) = ours {
                OURS.with(|count| count.set(count.get() + 1));
                WHY.with(|why| *why.borrow_mut().entry(where_).or_insert(0) += 1);
            }
            COUNTING.with(|on| on.set(false));
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

/// Starts a count on this thread: the blocks taken from here on, in total and of the app's own code.
fn start() {
    BLOCKS.with(|count| count.set(0));
    OURS.with(|count| count.set(0));
    WHY.with(|why| why.borrow_mut().clear());
}

/// The blocks this thread took from the heap since the count started.
fn taken() -> usize {
    BLOCKS.with(|count| count.get())
}

/// The blocks the app's own code took on this thread since the count started.
fn ours() -> usize {
    OURS.with(|count| count.get())
}

/// Where the app's own blocks went since the count started.
fn why() -> Vec<(usize, String)> {
    WHY.with(|why| {
        why.borrow()
            .iter()
            .map(|(where_, count)| (*count, where_.clone()))
            .collect()
    })
}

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

/// The blocks the app's own code takes drawing `pane` for `FRAMES` frames, once its caches are full,
/// and where they went.
fn our_blocks(app: &mut App, ctx: &egui::Context, pane: impl Fn(&mut App, &mut egui::Ui)) -> usize {
    let frame = |app: &mut App| {
        ctx.run_ui(window_input(Vec::new()), |ui| pane(app, ui))
            .drop_without_applying_deltas();
    };
    for _ in 0..WARM_UP {
        frame(app);
    }
    start();
    attributed(|| {
        for _ in 0..FRAMES {
            frame(app);
        }
    });
    ours()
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

    let narrow = our_blocks(&mut narrow, &context(), |app, ui| app.show_panels(ui));
    let wide = our_blocks(&mut wide, &context(), |app, ui| app.show_panels(ui));
    drop((narrow_ends, wide_ends));

    assert!(
        wide - narrow <= EXTRA * ROW_BLOCKS,
        "{EXTRA} more rows take {} blocks of the app's own over {FRAMES} frames, over the pinned \
         {ROW_BLOCKS} a row: {}",
        wide - narrow,
        why()
            .iter()
            .map(|(count, where_)| format!("{count} {where_}"))
            .collect::<Vec<_>>()
            .join("; ")
    );
}

// a bar that takes the server line or the database of its connection by copy rather than by borrow
// pays for it in every frame: the bar of an open connection stays within the blocks its pill, its
// health widget and its buttons cost today.
#[test]
fn the_bar_takes_no_block_for_the_connection_it_names() {
    let (mut app, ends) = app_with_links(1, 0);

    let got = our_blocks(&mut app, &context(), |app, ui| app.show_connection(ui));
    eprintln!(
        "BAR {got} WHY {:?}",
        why()
            .iter()
            .map(|(c, w)| format!("{c} {w}"))
            .collect::<Vec<_>>()
    );
    drop(ends);

    assert!(
        got <= BAR_BLOCKS,
        "the bar of an open connection takes {got} blocks of its own over {FRAMES} frames, over the \
         pinned {BAR_BLOCKS}: {}",
        why()
            .iter()
            .map(|(count, where_)| format!("{count} {where_}"))
            .collect::<Vec<_>>()
            .join("; ")
    );
}
