#[derive(Clone)]
pub struct FileEntry {
    pub name: String,
    pub extension: String,
    pub path: String,
    pub description: String,
    pub size: u64,
    pub modified: String,
    pub modified_order: u64,
}

impl FileEntry {
    pub fn new(
        name: &str,
        extension: &str,
        path: &str,
        description: &str,
        size: u64,
        modified: &str,
        modified_order: u64,
    ) -> Self {
        Self {
            name: name.to_string(),
            extension: extension.to_string(),
            path: path.to_string(),
            description: description.to_string(),
            size,
            modified: modified.to_string(),
            modified_order,
        }
    }
}
