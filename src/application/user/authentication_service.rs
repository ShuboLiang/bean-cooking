use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::user::entity::User;
use crate::domain::user::repository::UserRepository;
use crate::domain::shared::errors::{DomainError, Result};

#[async_trait]
pub trait AuthenticationService: Send + Sync {
    async fn authenticate(&self, email: &str, password: &str) -> Result<User>;
    async fn hash_password(&self, password: &str) -> Result<String>;
}

pub struct BcryptAuthenticationService;

impl BcryptAuthenticationService {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AuthenticationService for BcryptAuthenticationService {
    async fn authenticate(&self, email: &str, password: &str) -> Result<User> {
        // This will be implemented when we have a UserRepository implementation
        // For now, we just define the interface
        unimplemented!("AuthenticationService::authenticate requires a UserRepository implementation")
    }

    async fn hash_password(&self, password: &str) -> Result<String> {
        bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .map_err(|e| DomainError::Validation(format!("Failed to hash password: {}", e)))
    }
}

impl Default for BcryptAuthenticationService {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper function to verify password (used by infrastructure layer)
pub fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}