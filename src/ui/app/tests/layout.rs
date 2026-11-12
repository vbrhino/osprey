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
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets.push(chunk(3, 20, "value"));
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
fn grid_width(harness: &egui_kittest::Harness<'_, Probe>) -> f32 {
    harness.get_by_label("c2").rect().right() - harness.get_by_label("c0").rect().left()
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

// a fraction that is reset to the default on every window change throws the user's drag away.
#[test]
fn a_panel_dragged_by_hand_keeps_its_fraction_when_the_window_grows() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let edge = harness.state().left;
    harness.hover_at(egui::pos2(edge, 300.0));
    harness.run_steps(2);
    harness.drag_at(egui::pos2(edge, 300.0));
    harness.run_steps(2);
    harness.hover_at(egui::pos2(edge + 90.0, 300.0));
    harness.run_steps(2);
    harness.drop_at(egui::pos2(edge + 90.0, 300.0));
    harness.run_steps(3);
    let dragged = harness.state().left;
    assert!(dragged > edge + 50.0, "dragged from {edge} to {dragged}");

    harness.set_size(egui::vec2(1800.0, 600.0));
    harness.run_steps(4);
    let grown = harness.state().left;
    assert!((grown - dragged * 2.0).abs() < 3.0, "{dragged} → {grown}");
}

// columns sampled at the first window's width must widen with the window, or the extra width is
// an empty strip next to the grid.
#[test]
fn a_grid_opened_small_fills_the_window_after_it_grows() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let small = grid_width(&harness);

    harness.set_size(egui::vec2(1800.0, 600.0));
    harness.run_steps(5);
    let grown = grid_width(&harness);
    let room = harness.state().center;
    assert!(grown > small * 1.5, "grid width {small} → {grown}");
    assert!(grown > room - 70.0, "grid width {grown} of {room}");
}

// a column the user dragged is theirs: stretching it back to fit would undo their choice.
#[test]
fn a_column_dragged_by_hand_is_not_stretched_by_the_window() {
    let mut harness = harness(900.0);
    harness.run_steps(4);
    let border = harness.get_by_label("c1").rect().right() + 4.0;
    let y = harness.get_by_label("c1").rect().center().y;
    harness.hover_at(egui::pos2(border, y));
    harness.run_steps(2);
    harness.drag_at(egui::pos2(border, y));
    harness.run_steps(2);
    harness.hover_at(egui::pos2(border - 20.0, y));
    harness.run_steps(2);
    harness.drop_at(egui::pos2(border - 20.0, y));
    harness.run_steps(4);
    let dragged = grid_width(&harness);

    harness.set_size(egui::vec2(1800.0, 600.0));
    harness.run_steps(5);
    assert!(
        (grid_width(&harness) - dragged).abs() < 2.0,
        "grid width {dragged} → {}",
        grid_width(&harness)
    );
}
