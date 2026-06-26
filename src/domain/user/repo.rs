use async_trait::async_trait;

use super::{entity::User, value::UserId};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, anyhow::Error>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>, anyhow::Error>;
    async fn save(&self, user: &User) -> Result<(), anyhow::Error>;
    async fn list_all(&self) -> Result<Vec<User>, anyhow::Error>;
    #[allow(dead_code)]
    async fn delete(&self, id: &UserId) -> Result<(), anyhow::Error>;
}
