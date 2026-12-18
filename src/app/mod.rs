pub mod state;

use self::state::AppState;
use crate::ui::search::show_search_page;
use crate::ui::sidebar::show_sidebar;
use crate::ui::theme::setup_theme;
use eframe::egui;

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Настраиваем тёмную тему
        setup_theme(ctx);

        // Верхняя панель
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.add_space(10.0);

                ui.heading(
                    egui::RichText::new("FileSearch")
                        .size(22.0)
                        .strong()
                        .color(egui::Color32::from_rgb(100, 160, 255)),
                );

                ui.separator();

                ui.label(
                    egui::RichText::new("Интеллектуальный поиск файлов")
                        .color(egui::Color32::from_rgb(160, 170, 185)),
                );
            });

            ui.add_space(5.0);
        });

        // Левая панель навигации
        egui::SidePanel::left("sidebar")
            .exact_width(210.0)
            .resizable(false)
            .show(ctx, |ui| {
                show_sidebar(ui, &mut self.selected_page);
            });

        // Нижняя панель состояния
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);

                ui.label(egui::RichText::new("●").color(egui::Color32::from_rgb(230, 170, 70)));

                ui.label("Индекс не создан");

                ui.separator();

                ui.label("Файлов: 0");

                ui.separator();

                ui.label("Ожидание");
            });
        });

        // Основная рабочая область
        egui::CentralPanel::default().show(ctx, |ui| {
            let current_page = self.selected_page.clone();

            match current_page.as_str() {
                "Поиск" => show_search_page(self, ui),

                "Индексируемые папки" => {
                    ui.heading("Индексируемые папки");
                    ui.add_space(10.0);

                    ui.label("Здесь будет управление папками, содержимое которых индексируется.");

                    ui.add_space(15.0);

                    if ui.button("+ Добавить папку").clicked() {
                        // Позже подключим выбор папки через системный диалог.
                    }
                }

                "История" => {
                    ui.heading("История поиска");
                    ui.add_space(10.0);

                    ui.label("История запросов пока пуста.");
                }

                "Настройки" => {
                    ui.heading("Настройки приложения");
                    ui.add_space(10.0);

                    ui.label("Здесь будут параметры поиска и индексирования.");
                }

                _ => {}
            }
        });
    }
}
