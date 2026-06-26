use std::sync::Arc;

use crate::domain::user::{repo::UserRepository, service::PasswordHasher, service::TokenService};

#[derive(Clone)]
pub struct AuthState {
    pub repo: Arc<dyn UserRepository>,
    pub password_hasher: Arc<dyn PasswordHasher>,
    pub token_service: Arc<dyn TokenService>,
}

impl AuthState {
    pub fn new(
        repo: Arc<dyn UserRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        token_service: Arc<dyn TokenService>,
    ) -> Self {
        Self {
            repo,
            password_hasher,
            token_service,
        }
    }
}
