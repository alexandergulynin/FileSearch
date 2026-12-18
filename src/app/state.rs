use crate::models::file::FileEntry;

pub struct AppState {
    pub search_query: String,
    pub selected_page: String,
    pub selected_filter: String,
    pub search_performed: bool,
    pub selected_file: Option<usize>,
    pub sort_by: String,
    pub files: Vec<FileEntry>,
    pub status_message: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            selected_page: "Поиск".to_string(),
            selected_filter: "Все файлы".to_string(),
            search_performed: false,
            selected_file: None,
            sort_by: "По имени".to_string(),
            status_message: "Ожидание".to_string(),

            files: vec![
                FileEntry::new(
                    "Документ.docx",
                    "DOCX",
                    r"C:\Users\User\Documents",
                    "Совпадение найдено внутри документа.",
                    24576,
                    "Сегодня",
                    3,
                ),
                FileEntry::new(
                    "Отчёт.txt",
                    "TXT",
                    r"C:\Users\User\Desktop",
                    "Текстовый документ.",
                    8192,
                    "Вчера",
                    2,
                ),
                FileEntry::new(
                    "Изображение.png",
                    "PNG",
                    r"C:\Users\User\Pictures",
                    "Графический файл.",
                    1536000,
                    "На этой неделе",
                    1,
                ),
            ],
        }
    }
}
