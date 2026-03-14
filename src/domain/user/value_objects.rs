use serde::{Deserialize, Serialize};
use crate::domain::shared::errors::{DomainError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email(String);

impl Email {
    pub fn new(email: String) -> Result<Self> {
        if email.contains('@') && email.contains('.') {
            Ok(Email(email))
        } else {
            Err(DomainError::Validation("Invalid email format".to_string()))
        }
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PantryItem {
    pub ingredient_id: uuid::Uuid,
    pub amount: f32,
    pub unit: String,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl PantryItem {
    pub fn new(
        ingredient_id: uuid::Uuid,
        amount: f32,
        unit: String,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Self> {
        if amount <= 0.0 {
            return Err(DomainError::Validation("Amount must be positive".to_string()));
        }
        Ok(Self {
            ingredient_id,
            amount,
            unit,
            expires_at,
        })
    }
}
