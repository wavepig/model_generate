use tokio::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use chrono::{Utc, Duration, DateTime};
use anyhow::Result;
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Task {
    pub imgs: Vec<String>,
    pub target_dir: PathBuf,
    pub unique_name: String,
    pub submit_time: DateTime<Utc>,
}

#[derive(Default,Clone)]
pub struct MockQBModel {
    task: Arc<Mutex<Vec<Task>>>,
}

impl MockQBModel {
    pub async fn put_mission(&mut self, imgs: Vec<String>, target_dir: PathBuf, unique_name: String) {
        let submit_time = Utc::now();
        let mut w = self.task.lock().await;
        w.push(Task { imgs, target_dir, unique_name, submit_time })
    }

    pub async fn get_result(&mut self) -> Result<Option<String>> {
        let now = Utc::now();
        let mut w = self.task.lock().await;
        if let Some(pos) = w.iter().position(|t| now - t.submit_time > Duration::seconds(10)) {
            let t = w.remove(pos);

            std::fs::create_dir_all(&t.target_dir)?;
            let file_path = t.target_dir.join(format!("{}.glb", t.unique_name));

            let mut f = File::create(&file_path).await?;
            f.write(t.imgs.join("\n").as_bytes()).await?;
            f.flush().await?;

            Ok(Some(file_path.to_string_lossy().into_owned()))
        } else {
            Ok(None)
        }
    }
}
