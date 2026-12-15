
use eframe::egui;

struct FileSearchApp {
    search_query: String,
    selected_page: String,
}

impl Default for FileSearchApp {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            selected_page: "Поиск".to_string(),
        }
    }
}

impl eframe::App for FileSearchApp {
    fn update(
        &mut self,
        ctx: &egui::Context,                                                                                                            
        _frame: &mut eframe::Frame,
    ) {
        // Верхняя панель
        egui::TopBottomPanel::top("top_panel")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("FileSearch");
                    ui.separator();
                    ui.label("Интеллектуальный поиск файлов");
                });
            });

        // Левая панель навигации
        egui::SidePanel::left("sidebar")
            .default_width(190.0)
            .show(ctx, |ui| {
                ui.heading("Навигация");
                ui.add_space(15.0);

                for page in [
                    "Поиск",
                    "Индексируемые папки",
                    "История",
                    "Настройки",
                ] {
                    if ui.selectable_label(
                        self.selected_page == page,
                        page,
                    ).clicked() {
                        self.selected_page = page.to_string();
                    }
                }
            });

        // Нижняя панель состояния
        egui::TopBottomPanel::bottom("status_panel")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Индекс: не создан");
                    ui.separator();
                    ui.label("Файлов: 0");
                    ui.separator();
                    ui.label("Статус: ожидание");
                });
            });

        // Основная рабочая область
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.selected_page.as_str() {
                "Поиск" => self.show_search_page(ui),
                "Индексируемые папки" => {
                    ui.heading("Индексируемые папки");
                    ui.label("Здесь будет управление папками.");
                }
                "История" => {
                    ui.heading("История поиска");
                    ui.label("Здесь будут предыдущие запросы.");
                }
                "Настройки" => {
                    ui.heading("Настройки");
                    ui.label("Здесь будут настройки приложения.");
                }
                _ => {}
            }
        });
    }
}

impl FileSearchApp {
    fn show_search_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Поиск файлов");
        ui.add_space(15.0);

        // Строка поиска
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Введите название или содержимое файла...")
                    .desired_width(ui.available_width() - 90.0),
            );

            if ui.button("Найти").clicked() {
                println!("Поисковый запрос: {}", self.search_query);
            }
        });

        ui.add_space(15.0);

        // Фильтры
        ui.horizontal(|ui| {
            ui.label("Тип файлов:");
            ui.selectable_label(true, "Все");
            ui.selectable_label(false, "Документы");
            ui.selectable_label(false, "Изображения");
            ui.selectable_label(false, "Видео");
        });

        ui.separator();
        ui.add_space(10.0);

        ui.heading("Результаты поиска");
        ui.add_space(10.0);

        // Временные демонстрационные результаты
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("📄");
                ui.strong("Документ.docx");
            });

            ui.label("C:\\Users\\User\\Documents");
            ui.weak("Совпадение найдено внутри документа.");
        });

        ui.add_space(5.0);

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("📄");
                ui.strong("Отчёт.txt");
            });

            ui.label("C:\\Users\\User\\Desktop");
            ui.weak("Текстовый документ.");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "FileSearch",
        options,
        Box::new(|_cc| {
            Ok(Box::new(FileSearchApp::default()))
        }),
    )
}
