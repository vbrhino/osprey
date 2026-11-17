//! What the frames of an app take from the heap: the app hands its open connections to its trees
//! and to its bar without copying anything of them.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use super::*;

/// Connections the app holds open in both measured apps.
const LINKS: usize = 20;

/// Connections the wider app holds open on top of those, hidden from the panel by its filter.
const EXTRA: usize = 2;

/// Frames drawn before the count starts: the first frames of a window fill caches that later frames
/// do not touch again.
const WARM_UP: usize = 6;

/// Frames the count covers.
const FRAMES: usize = 10;

/// The database every connection of the measured apps runs its queries in.
const MASTER: &str = "master";

/// The allocator of the test binary: the system allocator, with a per-thread count of the blocks it
/// hands out.
struct Counted;

thread_local! {
    /// Blocks handed out on this thread since the count was last read.
    static BLOCKS: Cell<usize> = const { Cell::new(0) };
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

/// The blocks this thread took from the heap since the last read.
fn blocks() -> usize {
    BLOCKS.with(|count| count.replace(0))
}

/// What the test keeps of a connection thread: the commands the app sends it and the way to answer
/// on its behalf. Kept, because a channel the test drops reads as a thread that ended.
type Ends = (Receiver<Command>, Sender<Event>);

/// The app of a measured frame: `listed` saved connections the panel lists, `hidden` more saved
/// connections its filter hides, and a link open on every one of them, each running its queries in
/// `master`. The tab on screen is bound to the first listed connection, so the bar of an open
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
    // The panel draws the same rows in both apps: only what the app does for every connection it
    // holds open may cost the wider app a block.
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

/// The blocks `frames` frames of `app` take from the heap, after the caches of its first frames
/// are full.
fn blocks_in_frames(app: App) -> usize {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_context_setup(theme::install)
        // the bar's database combo carries no name of its own; that is no part of this card
        .with_accessibility_check(false)
        .build_eframe(|_| app);
    harness.run_steps(WARM_UP);
    blocks();
    harness.run_steps(FRAMES);
    blocks()
}

// a frame that copies the database of every open connection into a list for the trees, the name of
// every one of them into a window it never shows, or the server and database of the open one into
// the bar, grows with the connections the user has open: the wider app may not take one block more.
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
