use std::time::Duration;

#[derive(Debug, Default)]
pub struct ScanStats {
    pub files_found: usize,
    pub directories_scanned: usize,
    pub elapsed: Duration,
}
