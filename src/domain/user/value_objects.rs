use serde::{Deserialize, Serialize};
use crate::domain::shared::errors::{DomainError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email(String);

impl Email {
    /// Creates a new Email value object with validation
    ///
    /// # Arguments
    /// * `email` - String containing email address
    ///
    /// # Returns
    /// * `Ok(Email)` if email format is valid
    /// * `Err(DomainError)` if email format is invalid
    ///
    /// # Validation Rules
    /// - Must contain exactly one @ symbol
    /// - Local part must not be empty
    /// - Domain must have at least one dot
    /// - TLD must be at least 2 characters
    pub fn new(email: String) -> Result<Self> {
        // Basic email validation using standard library only
        // Domain layer must have ZERO external dependencies

        // Check for whitespace first (catches spaces, tabs, newlines)
        if email.contains(char::is_whitespace) {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        // Must contain exactly one @
        let at_count = email.matches('@').count();
        if at_count != 1 {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        let parts: Vec<&str> = email.split('@').collect();

        // Local part must not be empty
        let local = parts[0];
        if local.is_empty() {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        // Domain must exist and have at least one dot
        let domain = parts[1];
        if domain.is_empty() || !domain.contains('.') {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        // Domain must have valid structure (e.g., example.com)
        let domain_parts: Vec<&str> = domain.split('.').collect();
        if domain_parts.len() < 2 {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        // TLD must be at least 2 characters
        let tld = domain_parts.last().unwrap();
        if tld.len() < 2 {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        // Each domain part must not be empty
        if domain_parts.iter().any(|part| part.is_empty()) {
            return Err(DomainError::Validation("Invalid email format".to_string()));
        }

        Ok(Email(email))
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
