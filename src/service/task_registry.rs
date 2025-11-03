 use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct TaskRegistry {
    tasks: Arc<RwLock<HashMap<usize, String>>>,
}

impl Default for TaskRegistry {
    fn default() -> Self {
        TaskRegistry {
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl TaskRegistry {
    pub async fn register(&self, word_id: usize, url: String) {
        let mut tasks = self.tasks.write().await;
        tasks.insert(word_id, url);
    }

    pub async fn get_callback_url(&self, word_id: &usize) -> Option<String> {
        let tasks = self.tasks.read().await;
        tasks.get(word_id).cloned()
    }

    pub async fn remove(&self, word_id: &usize) {
        let mut tasks = self.tasks.write().await;
        tasks.remove(word_id);
    }

    pub async fn get_task_count(&self) -> usize {
        let tasks = self.tasks.read().await;
        tasks.len()
    }
    pub async fn get_all_tasks(&self) -> Option<HashMap<usize, String>> {
        let tasks = self.tasks.read().await;
        if tasks.is_empty() {
            None
        } else {
            Some(tasks.clone())
        }
    }
    pub async fn clear(&self) {
        let mut tasks = self.tasks.write().await;
        tasks.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::TaskRegistry;
    use tokio::runtime::Runtime;

    #[test]
    fn test_task_registry() {
        let rt = Runtime::new().unwrap();
        rt.block_on(async {
            let registry = TaskRegistry::default();

            registry
                .register(1, "http://callback.url/1".to_string())
                .await;
            assert_eq!(
                registry.get_callback_url(&1).await,
                Some("http://callback.url/1".to_string())
            );

            assert_eq!(registry.get_task_count().await, 1);

            registry.remove(&1).await;
            assert_eq!(registry.get_callback_url(&1).await, None);
            assert_eq!(registry.get_task_count().await, 0);

            registry.clear().await;
            assert_eq!(registry.get_task_count().await, 0);
        });
    }
}
