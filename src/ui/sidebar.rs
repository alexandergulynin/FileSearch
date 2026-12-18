use eframe::egui;

pub fn show_sidebar(ui: &mut egui::Ui, selected_page: &mut String) {
    ui.add_space(15.0);
    ui.add_space(5.0);

    ui.label(
        egui::RichText::new("РАБОЧАЯ ОБЛАСТЬ")
            .size(11.0)
            .color(egui::Color32::from_rgb(120, 135, 155))
            .strong(),
    );

    ui.add_space(10.0);

    for page in ["⌕  Поиск", "▣  Индексируемые папки", "◷  История"]
    {
        let page_name = match page {
            "⌕  Поиск" => "Поиск",
            "▣  Индексируемые папки" => "Индексируемые папки",
            "◷  История" => "История",
            _ => page,
        };

        let selected = *selected_page == page_name;

        let response = ui.selectable_label(selected, egui::RichText::new(page).size(14.0));

        if response.clicked() {
            *selected_page = page_name.to_string();
        }

        ui.add_space(4.0);
    }

    ui.add_space(20.0);

    ui.label(
        egui::RichText::new("ПРИЛОЖЕНИЕ")
            .size(11.0)
            .color(egui::Color32::from_rgb(120, 135, 155))
            .strong(),
    );

    ui.add_space(10.0);

    let selected = *selected_page == "Настройки";

    if ui.selectable_label(selected, "⚙  Настройки").clicked() {
        *selected_page = "Настройки".to_string();
    }
}
