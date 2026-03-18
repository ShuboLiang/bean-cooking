use uuid::Uuid;
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Serialize, Deserialize};
use chrono::{Duration, Utc};

use crate::domain::user::services::{PasswordHasher, TokenGenerator};
use crate::domain::shared::errors::{DomainError, Result};

/// Bcrypt + JWT 适配器
#[derive(Clone)]
pub struct BcryptJwtAdapter {
    jwt_secret: String,
}

impl BcryptJwtAdapter {
    pub fn new(jwt_secret: String) -> Self {
        Self { jwt_secret }
    }
}

impl PasswordHasher for BcryptJwtAdapter {
    fn hash(&self, password: &str) -> Result<String> {
        bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .map_err(|e| DomainError::Validation(format!("密码哈希失败: {}", e)))
    }

    fn verify(&self, password: &str, hash: &str) -> bool {
        bcrypt::verify(password, hash).unwrap_or(false)
    }
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

impl TokenGenerator for BcryptJwtAdapter {
    fn generate(&self, user_id: &Uuid) -> Result<String> {
        let now = Utc::now();
        let exp = (now + Duration::hours(24)).timestamp() as usize;
        let iat = now.timestamp() as usize;

        let claims = Claims {
            sub: user_id.to_string(),
            exp,
            iat,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        ).map_err(|e| DomainError::Validation(format!("生成 token 失败: {}", e)))
    }
}
