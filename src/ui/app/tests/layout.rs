use egui_kittest::kittest::Queryable;

use super::*;

/// The app on screen with the widths its areas were given in the last frame.
struct Probe {
    app: App,
    left: f32,
    right: f32,
    center: f32,
}

/// An app with a result of three narrow columns, in a window of `width` × 600.
fn harness(width: f32) -> egui_kittest::Harness<'static, Probe> {
    let (app, _sent, _events) = app_on_test_channels();
    harness_of(app, width)
}

/// `harness` on a given `app`.
fn harness_of(mut app: App, width: f32) -> egui_kittest::Harness<'static, Probe> {
    app.tabs.active().sets.push(Arc::new(chunk(3, 20, "value")));
    egui_kittest::Harness::builder()
        .with_context_setup(crate::ui::theme::install)
        .with_size(egui::vec2(width, 600.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, probe: &mut Probe| {
                probe.app.show_panels(ui);
                let id = |salt: &str| ui.scope_id().with(salt);
                let width = |salt: &str| {
                    egui::PanelState::load(ui.ctx(), id(salt)).map_or(0.0, |state| state.size().x)
                };
                probe.left = width("connections");
                probe.right = width("side");
                egui::CentralPanel::default().show(ui, |ui| {
                    probe.center = ui.available_width();
                    probe.app.show_results(ui);
                });
            },
            Probe {
                app,
                left: 0.0,
                right: 0.0,
                center: 0.0,
            },
        )
}

/// Width of the columns of the grid, from the first header to the last.
fn grid_width(harness: &egui_kittest::Harness<'_, Probe>, last: &str) -> f32 {
    harness.get_by_label(last).rect().right() - harness.get_by_label("c0").rect().left()
}

// panels that keep the width of the first, small window leave the added space unused.
#[test]
fn both_panels_and_the_results_area_grow_with_the_window() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let before = (
        harness.state().left,
        harness.state().right,
        harness.state().center,
    );

    harness.set_size(egui::vec2(1800.0, 1000.0));
    harness.run_steps(4);
    let state = harness.state();
    assert!(
        state.left > before.0 * 1.9,
        "left {} → {}",
        before.0,
        state.left
    );
    assert!(
        state.right > before.1 * 1.9,
        "right {} → {}",
        before.1,
        state.right
    );
    assert!(
        state.center > before.2 * 1.9,
        "centre {} → {}",
        before.2,
        state.center
    );
}

/// Drags the pointer from `from` by `by` points along x and lets go.
fn drag(harness: &mut egui_kittest::Harness<'_, Probe>, from: egui::Pos2, by: f32) {
    harness.hover_at(from);
    harness.run_steps(2);
    harness.drag_at(from);
    harness.run_steps(2);
    harness.hover_at(from + egui::vec2(by, 0.0));
    harness.run_steps(2);
    harness.drop_at(from + egui::vec2(by, 0.0));
    harness.run_steps(4);
}

// a fraction that is reset to the default on every window change throws the user's drag away; the
// two panels keep theirs apart.
#[test]
fn a_panel_dragged_by_hand_keeps_its_fraction_when_the_window_grows() {
    for left in [true, false] {
        let mut harness = harness(900.0);
        harness.run_steps(4);
        let width = |h: &egui_kittest::Harness<'_, Probe>| {
            if left {
                h.state().left
            } else {
                h.state().right
            }
        };
        let before = width(&harness);
        let (edge, by) = if left {
            (before, 90.0)
        } else {
            (900.0 - before, -60.0)
        };
        drag(&mut harness, egui::pos2(edge, 300.0), by);
        let dragged = width(&harness);
        assert!(
            (dragged - before).abs() > 40.0,
            "left={left}: dragged from {before} to {dragged}"
        );

        harness.set_size(egui::vec2(1800.0, 1000.0));
        harness.run_steps(4);
        let grown = width(&harness);
        assert!(
            (grown - dragged * 2.0).abs() < 3.0,
            "left={left}: {dragged} → {grown}"
        );
    }
}

// columns sampled at the first window's width must widen with the window, or the extra width is
// an empty strip next to the grid.
#[test]
fn a_grid_opened_small_fills_the_window_after_it_grows() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let small = grid_width(&harness, "c2");

    harness.set_size(egui::vec2(1800.0, 1000.0));
    harness.run_steps(5);
    let grown = grid_width(&harness, "c2");
    let room = harness.state().center;
    assert!(grown > small * 1.5, "grid width {small} → {grown}");
    assert!(grown > room - 70.0, "grid width {grown} of {room}");
}

// a column the user dragged is theirs: stretching it back to fit would undo their choice.
#[test]
fn a_column_dragged_by_hand_is_not_stretched_by_the_window() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let before = grid_width(&harness, "c2");
    let header = harness.get_by_label("c1").rect();
    drag(
        &mut harness,
        egui::pos2(header.right() + 4.0, header.center().y),
        -20.0,
    );
    let dragged = grid_width(&harness, "c2");
    assert!(dragged < before - 10.0, "grid width {before} → {dragged}");

    harness.set_size(egui::vec2(1800.0, 1000.0));
    harness.run_steps(5);
    let after = grid_width(&harness, "c2");
    assert!(
        (after - dragged).abs() < 2.0,
        "grid width {dragged} → {after}"
    );
}

// a drag that outlived its result set would freeze every later result at its first widths.
#[test]
fn a_new_result_fills_the_window_again_after_a_column_was_dragged() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let header = harness.get_by_label("c1").rect();
    drag(
        &mut harness,
        egui::pos2(header.right() + 4.0, header.center().y),
        -20.0,
    );
    harness.set_size(egui::vec2(1800.0, 1000.0));
    harness.run_steps(4);

    harness.state_mut().app.tabs.active().sets[0] = Arc::new(chunk(4, 20, "other"));
    harness.run_steps(5);
    let room = harness.state().center;
    let width = grid_width(&harness, "c3");
    assert!(width > room - 70.0, "grid width {width} of {room}");
}

// a fold that forgets a dragged width strands the user at the default width; folding one panel
// must leave the other where it was.
#[test]
fn a_folded_panel_unfolds_at_the_width_it_was_dragged_to() {
    for (hide, show, left) in [
        (HIDE_CONNECTIONS, SHOW_CONNECTIONS, true),
        (HIDE_SIDE, SHOW_SIDE, false),
    ] {
        let mut harness = harness(900.0);
        harness.run_steps(4);
        let width = |h: &egui_kittest::Harness<'_, Probe>| {
            if left {
                h.state().left
            } else {
                h.state().right
            }
        };
        let other = |h: &egui_kittest::Harness<'_, Probe>| {
            if left {
                h.state().right
            } else {
                h.state().left
            }
        };
        let default = width(&harness);
        let (edge, by) = if left {
            (default, 90.0)
        } else {
            (900.0 - default, -60.0)
        };
        drag(&mut harness, egui::pos2(edge, 300.0), by);
        let before = width(&harness);
        assert!(
            (before - default).abs() > 40.0,
            "dragged {default} → {before}"
        );
        let neighbour = other(&harness);
        let center = harness.state().center;

        harness.get_by_label(hide).click();
        harness.run_steps(4);
        assert!(harness.query_by_label(hide).is_none(), "{hide} still there");
        assert!(
            harness.state().center > center + before - 60.0,
            "centre {center} → {}",
            harness.state().center
        );
        assert!(
            (other(&harness) - neighbour).abs() < 1.0,
            "the other panel moved"
        );

        harness.get_by_label(show).click();
        harness.run_steps(4);
        assert!(harness.query_by_label(show).is_none(), "{show} still there");
        assert!(
            (width(&harness) - before).abs() < 1.0,
            "width {before} → {}",
            width(&harness)
        );
    }
}

// an app that starts without reading the stored state, or reads the other panel's, opens panels the
// user had folded.
#[test]
fn panels_folded_in_the_store_start_folded() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .set_panel_collapsed(CONNECTIONS_PANEL, true)
        .expect("fold");
    let (app, _sent, _events) = app_on_channels(Some(store), None);
    let mut harness = harness_of(app, 900.0);
    harness.run_steps(3);

    assert!(harness.query_by_label(SHOW_CONNECTIONS).is_some());
    assert!(harness.query_by_label(HIDE_CONNECTIONS).is_none());
    assert!(harness.query_by_label(HIDE_SIDE).is_some());
    assert!(harness.query_by_label(SHOW_SIDE).is_none());
}

// a store that refuses the write must not keep the panel from folding, and must say why.
#[test]
fn a_fold_that_cannot_be_stored_still_folds_and_says_why() {
    let store = Store::open_in_memory().expect("in memory store");
    store_that_takes_no_settings(&store);
    let (app, _sent, _events) = app_on_channels(Some(store), None);
    let mut harness = harness_of(app, 900.0);
    harness.run_steps(2);

    harness.get_by_label(HIDE_CONNECTIONS).click();
    harness.run_steps(3);

    assert!(harness.state().app.connections_folded);
    assert!(
        harness
            .state()
            .app
            .settings_error
            .as_deref()
            .is_some_and(|error| error.starts_with("panel state is not saved"))
    );
}

// Cmd/Ctrl+B and Cmd/Ctrl+Alt+B each fold their own panel: Alt swallowed by the plain shortcut folds
// both, and the choice has to reach the store for the next start.
#[test]
fn the_shortcuts_fold_one_panel_each_and_the_choice_is_stored() {
    let mut harness = harness(900.0);
    harness.run_steps(2);

    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    harness.run_steps(2);
    assert!(harness.state().app.connections_folded);
    assert!(!harness.state().app.side_folded);

    harness.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::ALT,
        egui::Key::B,
    );
    harness.run_steps(2);
    assert!(harness.state().app.connections_folded);
    assert!(harness.state().app.side_folded);
    let app = &harness.state().app;
    assert!(
        store(app)
            .panel_collapsed(CONNECTIONS_PANEL)
            .expect("stored")
    );
    assert!(store(app).panel_collapsed(SIDE_PANEL).expect("stored"));

    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    harness.run_steps(2);
    assert!(!harness.state().app.connections_folded);
    assert!(harness.state().app.side_folded);
}

// a strip that only reacts on its caret hides the way back: a click in the middle of the strip, far
// from the caret, must unfold the panel.
#[test]
fn a_click_in_the_middle_of_a_strip_unfolds_its_panel() {
    for (hide, show, x) in [
        (HIDE_CONNECTIONS, SHOW_CONNECTIONS, 14.0),
        (HIDE_SIDE, SHOW_SIDE, 900.0 - 14.0),
    ] {
        let mut harness = harness(900.0);
        harness.run_steps(4);
        harness.get_by_label(hide).click();
        harness.run_steps(4);
        assert!(harness.query_by_label(show).is_some(), "{show} missing");

        let point = egui::pos2(x, 400.0);
        harness
            .input_mut()
            .events
            .push(egui::Event::PointerMoved(point));
        for pressed in [true, false] {
            harness.input_mut().events.push(egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        harness.run_steps(4);
        assert!(harness.query_by_label(show).is_none(), "{show} still there");
        assert!(harness.query_by_label(hide).is_some(), "{hide} missing");
    }
}
