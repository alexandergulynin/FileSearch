use eframe::egui;

// Цветовая схема приложения
pub fn setup_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = egui::Color32::from_rgb(25, 30, 40);
    visuals.window_fill = egui::Color32::from_rgb(30, 36, 48);
    visuals.extreme_bg_color = egui::Color32::from_rgb(19, 24, 33);
    visuals.faint_bg_color = egui::Color32::from_rgb(35, 42, 55);

    visuals.selection.bg_fill = egui::Color32::from_rgb(55, 100, 170);

    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(38, 46, 60);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(52, 65, 85);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(55, 110, 190);

    visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(210, 218, 230);

    ctx.set_visuals(visuals);
}
