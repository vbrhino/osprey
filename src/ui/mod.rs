//! The egui interface.

/// The ids of the widgets a frame asked egui for focus with. egui gives a node in the
/// accessibility tree to every focus-interested widget, and names that node after the widget's id,
/// which is how a test counts the ids a long list hands egui: egui keeps a rect for every
/// focus-interested id it has ever seen, and only prunes that map while the user walks the ui with
/// Tab or the arrow keys.
#[cfg(test)]
pub(crate) fn focus_ids(out: &egui::FullOutput) -> Vec<egui::accesskit::NodeId> {
    out.platform_output
        .accesskit_update
        .as_ref()
        .map_or_else(Vec::new, |update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.supports_action(egui::accesskit::Action::Focus))
                .map(|(node, _)| *node)
                .collect()
        })
}

/// One frame of `draw` in the scroll area a panel draws its tree in, and the ids that frame asked
/// egui for focus with — [`focus_ids`] read off a frame the test does not keep. The trees are drawn
/// as their panel draws them: a scroll area that keeps the panel's size, so a frame lays out the
/// rows its viewport shows and keeps the space of the rows outside it.
#[cfg(test)]
pub(crate) fn asked_focus(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    mut draw: impl FnMut(&mut egui::Ui),
) -> Vec<egui::accesskit::NodeId> {
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 400.0),
            )),
            focused: true,
            events,
            ..Default::default()
        },
        |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| draw(ui));
        },
    );
    let ids = focus_ids(&output);
    output.drop_without_applying_deltas();
    ids
}

pub mod ai_panel;
pub mod app;
pub mod cell_view;
pub mod complete;
pub mod conn_tree;
pub mod connect;
pub mod console_strip;
pub mod details_view;
pub mod doc_view;
pub mod editor;
pub mod explorer;
pub mod filter_bar;
pub mod grid;
pub mod health_widget;
pub mod history;
pub mod icons;
pub mod index_tree;
pub mod key_header;
pub mod key_tree;
pub mod key_view;
pub mod link;
pub mod palette;
pub mod password_prompt;
pub mod plan_view;
pub mod profiles;
pub mod run_gate;
pub mod schema_compare;
pub mod session;
pub mod settings;
pub mod tabs;
pub mod text_fit;
pub mod theme;
pub mod topic_tree;
pub mod topic_view;
pub(crate) mod transfer;
pub mod tree;
pub(crate) mod unlock;
pub mod value_view;
pub(crate) mod welcome;
