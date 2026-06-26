use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::RwLock;

use async_trait::async_trait;
use tokio::fs;

use crate::domain::user::entity::User;
use crate::domain::user::repo::UserRepository;
use crate::domain::user::value::UserId;

pub struct JsonUserRepository {
    data_dir: PathBuf,
    // In-memory cache: username → user for quick lookups
    username_index: RwLock<HashMap<String, UserId>>,
}

impl JsonUserRepository {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            username_index: RwLock::new(HashMap::new()),
        }
    }

    fn user_file_path(&self, id: &UserId) -> PathBuf {
        self.data_dir.join("users").join(format!("{}.json", id))
    }

    fn users_dir(&self) -> PathBuf {
        self.data_dir.join("users")
    }

    async fn ensure_dir(&self) -> Result<(), anyhow::Error> {
        fs::create_dir_all(self.users_dir()).await?;
        Ok(())
    }

    async fn read_user_file(&self, id: &UserId) -> Result<Option<User>, anyhow::Error> {
        let path = self.user_file_path(id);
        if !path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(&path).await?;
        let user: User = serde_json::from_str(&content)?;
        Ok(Some(user))
    }

    async fn write_user_file(&self, user: &User) -> Result<(), anyhow::Error> {
        self.ensure_dir().await?;
        let path = self.user_file_path(&user.id);
        let content = serde_json::to_string_pretty(user)?;
        fs::write(&path, content).await?;
        Ok(())
    }
}

#[async_trait]
impl UserRepository for JsonUserRepository {
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, anyhow::Error> {
        self.read_user_file(id).await
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, anyhow::Error> {
        // Check the username index first (clone to drop RwLock guard before await)
        let user_id_opt = self.username_index.read().unwrap().get(username).cloned();
        if let Some(user_id) = user_id_opt {
            return self.find_by_id(&user_id).await;
        }

        // Fallback: scan all user files
        self.ensure_dir().await?;
        let mut entries = fs::read_dir(self.users_dir()).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                let content = fs::read_to_string(&path).await?;
                if let Ok(user) = serde_json::from_str::<User>(&content) {
                    if user.username.eq_ignore_ascii_case(username) {
                        self.username_index
                            .write()
                            .unwrap()
                            .insert(username.to_lowercase(), user.id.clone());
                        return Ok(Some(user));
                    }
                }
            }
        }
        Ok(None)
    }

    async fn save(&self, user: &User) -> Result<(), anyhow::Error> {
        self.write_user_file(user).await?;
        // Update index
        self.username_index
            .write()
            .unwrap()
            .insert(user.username.to_lowercase(), user.id.clone());
        Ok(())
    }

    async fn list_all(&self) -> Result<Vec<User>, anyhow::Error> {
        self.ensure_dir().await?;
        let mut users = Vec::new();
        let mut entries = fs::read_dir(self.users_dir()).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                let content = fs::read_to_string(&path).await?;
                if let Ok(user) = serde_json::from_str::<User>(&content) {
                    users.push(user);
                }
            }
        }
        Ok(users)
    }

    async fn delete(&self, id: &UserId) -> Result<(), anyhow::Error> {
        let path = self.user_file_path(id);
        if path.exists() {
            // Remove from index before deleting file
            if let Some(user) = self.read_user_file(id).await? {
                self.username_index
                    .write()
                    .unwrap()
                    .remove(&user.username.to_lowercase());
            }
            fs::remove_file(&path).await?;
        }
        Ok(())
    }
}
