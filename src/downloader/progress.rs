use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ProgressInfo {
    pub total_files: usize,
    pub completed_files: usize,
    pub failed_files: usize,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct FileProgress {
    pub url: String,
    pub status: FileStatus,
    pub size: Option<u64>,
    pub downloaded: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum FileStatus {
    Pending,
    Downloading,
    Completed,
    Failed,
}

pub struct ProgressTracker {
    files: Arc<Mutex<HashMap<String, FileProgress>>>,
}

impl ProgressTracker {
    pub fn new() -> Self {
        Self {
            files: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn add_file(&self, url: String) {
        let mut files = self.files.lock().await;
        files.insert(url.clone(), FileProgress {
            url,
            status: FileStatus::Pending,
            size: None,
            downloaded: 0,
            error: None,
        });
    }

    pub async fn start_download(&self, url: &str, size: Option<u64>) {
        let mut files = self.files.lock().await;
        if let Some(progress) = files.get_mut(url) {
            progress.status = FileStatus::Downloading;
            progress.size = size;
        }
    }

    pub async fn update_progress(&self, url: &str, downloaded: u64) {
        let mut files = self.files.lock().await;
        if let Some(progress) = files.get_mut(url) {
            progress.downloaded = downloaded;
        }
    }

    pub async fn complete_download(&self, url: &str) {
        let mut files = self.files.lock().await;
        if let Some(progress) = files.get_mut(url) {
            progress.status = FileStatus::Completed;
        }
    }

    pub async fn fail_download(&self, url: &str, error: String) {
        let mut files = self.files.lock().await;
        if let Some(progress) = files.get_mut(url) {
            progress.status = FileStatus::Failed;
            progress.error = Some(error);
        }
    }

    pub async fn get_overall_progress(&self) -> ProgressInfo {
        let files = self.files.lock().await;
        
        let total_files = files.len();
        let mut completed_files = 0;
        let mut failed_files = 0;
        let mut total_bytes = 0;
        let mut downloaded_bytes = 0;

        for progress in files.values() {
            match progress.status {
                FileStatus::Completed => completed_files += 1,
                FileStatus::Failed => failed_files += 1,
                _ => {}
            }

            if let Some(size) = progress.size {
                total_bytes += size;
            }
            downloaded_bytes += progress.downloaded;
        }

        ProgressInfo {
            total_files,
            completed_files,
            failed_files,
            total_bytes,
            downloaded_bytes,
        }
    }

    pub async fn get_file_progress(&self, url: &str) -> Option<FileProgress> {
        let files = self.files.lock().await;
        files.get(url).cloned()
    }

    pub async fn get_all_files(&self) -> Vec<FileProgress> {
        let files = self.files.lock().await;
        files.values().cloned().collect()
    }
}