use std::sync::Arc;
use thiserror::Error;
use uuid::Uuid;

use super::dto::{AuthResponse, LoginRequest, RegisterRequest, UserInfo};
use crate::domain::user::{
    entity::User,
    repo::UserRepository,
    service::PasswordHasher,
    value::{Role, UserId},
};
use crate::domain::user::service::TokenService;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid username or password")]
    InvalidCredentials,
    #[error("Username already exists")]
    UsernameAlreadyExists,
    #[error("User not found")]
    UserNotFound,
    #[error("Internal error: {0}")]
    Internal(String),
}

pub struct AuthAppService {
    user_repo: Arc<dyn UserRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
    token_service: Arc<dyn TokenService>,
}

impl AuthAppService {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        token_service: Arc<dyn TokenService>,
    ) -> Self {
        Self {
            user_repo,
            password_hasher,
            token_service,
        }
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<AuthResponse, AuthError> {
        // Validate input
        if req.username.trim().is_empty() || req.password.trim().is_empty() {
            return Err(AuthError::InvalidCredentials);
        }

        // Check if username already exists
        if self
            .user_repo
            .find_by_username(&req.username)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .is_some()
        {
            return Err(AuthError::UsernameAlreadyExists);
        }

        // Hash password
        let password_hash = self
            .password_hasher
            .hash(&req.password)
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        // Create user (first user is admin)
        let role = if self
            .user_repo
            .list_all()
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .is_empty()
        {
            Role::Admin
        } else {
            Role::User
        };

        let user = User::new(req.username, password_hash, role);
        self.user_repo
            .save(&user)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        let token = self
            .token_service
            .generate_token(&user.id.to_string(), &user.role.to_string())
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(AuthResponse {
            token,
            user: UserInfo::from_user(&user),
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, AuthError> {
        // Find user by username
        let user = self
            .user_repo
            .find_by_username(&req.username)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::InvalidCredentials)?;

        // Verify password
        let valid = self
            .password_hasher
            .verify(&req.password, &user.password_hash)
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        if !valid {
            return Err(AuthError::InvalidCredentials);
        }

        let token = self
            .token_service
            .generate_token(&user.id.to_string(), &user.role.to_string())
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(AuthResponse {
            token,
            user: UserInfo::from_user(&user),
        })
    }

    pub async fn me(&self, user_id: &Uuid) -> Result<UserInfo, AuthError> {
        let user_id = UserId::from(user_id.clone());
        let user = self
            .user_repo
            .find_by_id(&user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        Ok(UserInfo::from_user(&user))
    }
}
