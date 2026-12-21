pub mod stats;

use crate::models::file::FileEntry;
use chrono::{DateTime, Local};
use rayon::prelude::*;
use stats::ScanStats;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use std::time::UNIX_EPOCH;

/// Сканирует указанную директорию и возвращает найденные файлы.

pub fn scan_directory(root: impl AsRef<Path>) -> io::Result<(Vec<FileEntry>, ScanStats)> {
    let start = Instant::now();

    let directories_scanned = AtomicUsize::new(0);

    let files = scan_recursive(root.as_ref(), &directories_scanned)?;

    let stats = ScanStats {
        files_found: files.len(),
        directories_scanned: directories_scanned.load(Ordering::Relaxed),
        elapsed: start.elapsed(),
    };

    Ok((files, stats))
}

fn scan_recursive(
    directory: &Path,
    directories_scanned: &AtomicUsize,
) -> io::Result<Vec<FileEntry>> {
    let entries = fs::read_dir(directory)?;

    // Учитываем успешно открытую директорию.
    directories_scanned.fetch_add(1, Ordering::Relaxed);

    let entries: Vec<_> = entries.filter_map(Result::ok).collect();

    let files: Vec<FileEntry> = entries
        .into_par_iter()
        .flat_map(|entry| {
            let path = entry.path();

            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => return Vec::new(),
            };

            if file_type.is_dir() {
                return scan_recursive(&path, directories_scanned).unwrap_or_default();
            }

            if !file_type.is_file() {
                return Vec::new();
            }

            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(_) => return Vec::new(),
            };

            let name = entry.file_name().to_string_lossy().into_owned();

            let extension = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();

            let modified_time = metadata.modified().ok();

            let modified_order = modified_time
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_secs())
                .unwrap_or(0);

            let modified = modified_time
                .map(|time| {
                    let datetime: DateTime<Local> = time.into();
                    datetime.format("%d.%m.%Y %H:%M").to_string()
                })
                .unwrap_or_else(|| "Неизвестно".to_string());

            vec![FileEntry::new(
                &name,
                &extension,
                &path.to_string_lossy(),
                "",
                metadata.len(),
                &modified,
                modified_order,
            )]
        })
        .collect();

    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    #[test]
    fn scans_nested_directories() {
        let root = env::temp_dir().join("file_search_test");

        let nested = root.join("nested");

        fs::create_dir_all(&nested).unwrap();

        fs::write(root.join("first.txt"), "Hello Rust").unwrap();
        fs::write(nested.join("second.md"), "# Test").unwrap();

        let (files, stats) = scan_directory(&root).unwrap();

        println!("Файлов: {}", stats.files_found);
        println!("Директорий: {}", stats.directories_scanned);
        println!("Время: {:?}", stats.elapsed);

        assert_eq!(files.len(), 2);
        assert_eq!(stats.files_found, 2);
        assert_eq!(stats.directories_scanned, 2);

        println!("Найдено файлов: {}", files.len());

        for file in &files {
            println!("{} | {} | {} байт", file.name, file.extension, file.size);
        }

        fs::remove_dir_all(&root).unwrap();
    }
}
