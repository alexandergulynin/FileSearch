use eframe::egui;

struct FileSearchApp {
    search_query: String,
    selected_page: String,
    selected_filter: String,
    search_performed: bool,
}

impl Default for FileSearchApp {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            selected_page: "Поиск".to_string(),
            selected_filter: "Все файлы".to_string(),
            search_performed: false,
        }
    }
}

impl eframe::App for FileSearchApp {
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

                    let selected = self.selected_page == page_name;

                    let response =
                        ui.selectable_label(selected, egui::RichText::new(page).size(14.0));

                    if response.clicked() {
                        self.selected_page = page_name.to_string();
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

                let selected = self.selected_page == "Настройки";

                if ui.selectable_label(selected, "⚙  Настройки").clicked() {
                    self.selected_page = "Настройки".to_string();
                }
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
                "Поиск" => self.show_search_page(ui),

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

impl FileSearchApp {
    fn show_search_page(&mut self, ui: &mut egui::Ui) {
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
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Введите название или содержимое файла...")
                    .margin(egui::vec2(12.0, 10.0)),
            );

            if ui.add_sized([40.0, 40.0], egui::Button::new("×")).clicked() {
                self.search_query.clear();
                self.search_performed = false;
            }

            if ui
                .add_sized(
                    [75.0, 40.0],
                    egui::Button::new(egui::RichText::new("Найти").strong())
                        .fill(egui::Color32::from_rgb(55, 110, 200)),
                )
                .clicked()
            {
                self.search_performed = !self.search_query.trim().is_empty();
            }
        });

        ui.add_space(18.0);

        // Фильтры
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Тип файлов:").color(egui::Color32::from_rgb(155, 165, 185)),
            );

            ui.add_space(5.0);

            for filter in ["Все файлы", "Документы", "Изображения", "Видео", "Аудио"]
            {
                if ui
                    .selectable_label(self.selected_filter == filter, filter)
                    .clicked()
                {
                    self.selected_filter = filter.to_string();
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

            if self.search_performed {
                ui.label(
                    egui::RichText::new("2 демонстрационных результата")
                        .size(12.0)
                        .color(egui::Color32::from_rgb(130, 145, 165)),
                );
            }
        });

        ui.add_space(12.0);

        if self.search_performed {
            if self.selected_filter == "Все файлы" || self.selected_filter == "Документы"
            {
                result_card(
                    ui,
                    "DOCX",
                    "Документ.docx",
                    "C:\\Users\\User\\Documents",
                    "Совпадение найдено внутри документа.",
                    "Сегодня",
                    "24 КБ",
                );

                ui.add_space(8.0);

                result_card(
                    ui,
                    "TXT",
                    "Отчёт.txt",
                    "C:\\Users\\User\\Desktop",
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
                // Значок формата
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

// Цветовая схема приложения
fn setup_theme(ctx: &egui::Context) {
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

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([850.0, 550.0]),
        ..Default::default()
    };

    eframe::run_native(
        "FileSearch",
        options,
        Box::new(|_cc| Ok(Box::new(FileSearchApp::default()))),
    )
}
