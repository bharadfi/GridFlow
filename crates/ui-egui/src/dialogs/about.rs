use super::Dialog;

/// Help ▸ About GridFlow: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.heading("GridFlow");
            ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.add_space(4.0);
            ui.label("An open-source, Rust-native spreadsheet by FBH, based on GridCraft.");
            ui.hyperlink_to("github.com/bharadfi/GridFlow", "https://github.com/bharadfi/GridFlow");
            ui.small("MIT OR Apache-2.0. Copyright (c) 2026 FBH. Based on GridCraft: Copyright (c) 2026 ArtCraft Team and the GridCraft contributors.");
        }
    }
}
