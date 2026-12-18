use crate::app::state::AppState;
use eframe::egui;

pub fn show_search_page(state: &mut AppState, ui: &mut egui::Ui) {
    ui.add_space(15.0);

    ui.heading(egui::RichText::new("Поиск файлов").size(25.0).strong());

    ui.add_space(5.0);

    ui.label(
        egui::RichText::new("Находите документы по названию, пути или содержимому.")
            .color(egui::Color32::from_rgb(145, 155, 175)),
    );

    ui.add_space(22.0);

    // Поисковая строка
    ui.horizontal(|ui| {
        let available = ui.available_width();
        let input_width = (available - 115.0).max(150.0);

        ui.add_sized(
            [input_width, 40.0],
            egui::TextEdit::singleline(&mut state.search_query)
                .hint_text("Введите название или содержимое файла...")
                .margin(egui::vec2(12.0, 10.0)),
        );

        if ui.add_sized([40.0, 40.0], egui::Button::new("×")).clicked() {
            state.search_query.clear();
            state.search_performed = false;
        }

        if ui
            .add_sized(
                [75.0, 40.0],
                egui::Button::new(egui::RichText::new("Найти").strong())
                    .fill(egui::Color32::from_rgb(55, 110, 200)),
            )
            .clicked()
        {
            state.search_performed = !state.search_query.trim().is_empty();
        }
    });

    ui.add_space(18.0);

    // Фильтры
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Тип файлов:").color(egui::Color32::from_rgb(155, 165, 185)));

        ui.add_space(5.0);

        for filter in ["Все файлы", "Документы", "Изображения", "Видео", "Аудио"]
        {
            if ui
                .selectable_label(state.selected_filter == filter, filter)
                .clicked()
            {
                state.selected_filter = filter.to_string();
            }
        }
    });

    ui.add_space(20.0);
    ui.separator();
    ui.add_space(15.0);

    // Заголовок результатов
    ui.horizontal(|ui| {
        ui.heading("Результаты");

        ui.add_space(5.0);

        if state.search_performed {
            ui.label(
                egui::RichText::new("2 демонстрационных результата")
                    .size(12.0)
                    .color(egui::Color32::from_rgb(130, 145, 165)),
            );
        }
    });

    ui.add_space(12.0);

    if state.search_performed {
        if state.selected_filter == "Все файлы" || state.selected_filter == "Документы"
        {
            result_card(
                ui,
                "DOCX",
                "Документ.docx",
                r"C:\Users\User\Documents",
                "Совпадение найдено внутри документа.",
                "Сегодня",
                "24 КБ",
            );

            ui.add_space(8.0);

            result_card(
                ui,
                "TXT",
                "Отчёт.txt",
                r"C:\Users\User\Desktop",
                "Найдено совпадение в текстовом содержимом.",
                "Вчера",
                "8 КБ",
            );
        } else {
            ui.label("В этой категории демонстрационных результатов нет.");
        }
    } else {
        ui.vertical_centered(|ui| {
            ui.add_space(65.0);

            ui.label(
                egui::RichText::new("⌕")
                    .size(48.0)
                    .color(egui::Color32::from_rgb(90, 110, 140)),
            );

            ui.add_space(8.0);

            ui.label(egui::RichText::new("Начните поиск").size(18.0).strong());

            ui.label(
                egui::RichText::new("Введите запрос, чтобы найти нужные файлы.")
                    .color(egui::Color32::from_rgb(135, 145, 165)),
            );
        });
    }
}

// Карточка найденного файла
fn result_card(
    ui: &mut egui::Ui,
    extension: &str,
    name: &str,
    path: &str,
    description: &str,
    modified: &str,
    size: &str,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(35, 42, 55))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(48, 57, 73)))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(45, 70, 105))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(extension)
                                .size(12.0)
                                .strong()
                                .color(egui::Color32::from_rgb(140, 190, 255)),
                        );
                    });

                ui.add_space(5.0);

                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(name).size(15.0).strong());

                    ui.label(
                        egui::RichText::new(path)
                            .size(11.0)
                            .color(egui::Color32::from_rgb(135, 150, 170)),
                    );

                    ui.add_space(5.0);

                    ui.label(
                        egui::RichText::new(description)
                            .size(12.0)
                            .color(egui::Color32::from_rgb(180, 190, 205)),
                    );

                    ui.add_space(5.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(modified)
                                .size(11.0)
                                .color(egui::Color32::from_rgb(125, 140, 160)),
                        );

                        ui.separator();

                        ui.label(
                            egui::RichText::new(size)
                                .size(11.0)
                                .color(egui::Color32::from_rgb(125, 140, 160)),
                        );
                    });
                });
            });
        });
}
