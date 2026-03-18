use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::domain::shared::errors::{DomainError, Result};

/// 邮箱值对象
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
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
        // 基础邮箱验证，仅使用标准库
        // 域层必须零外部依赖

        // 首先检查空格（包括空格、制表符、换行符）
        if email.contains(char::is_whitespace) {
            return Err(DomainError::Validation("邮箱地址不能包含空格".to_string()));
        }

        // 必须恰好包含一个 @ 符号
        let at_count = email.matches('@').count();
        if at_count != 1 {
            return Err(DomainError::Validation("邮箱地址必须包含恰好一个 @ 符号".to_string()));
        }

        let parts: Vec<&str> = email.split('@').collect();

        // 本地部分不能为空
        let local = parts[0];
        if local.is_empty() {
            return Err(DomainError::Validation("邮箱地址的本地部分不能为空（@ 符号前）".to_string()));
        }

        // 域名必须存在且至少包含一个点
        let domain = parts[1];
        if domain.is_empty() {
            return Err(DomainError::Validation("邮箱地址的域名部分不能为空（@ 符号后）".to_string()));
        }

        if !domain.contains('.') {
            return Err(DomainError::Validation("邮箱地址的域名必须包含至少一个点号（例如：example.com）".to_string()));
        }

        // 域名必须有有效结构（例如：example.com）
        let domain_parts: Vec<&str> = domain.split('.').collect();
        if domain_parts.len() < 2 {
            return Err(DomainError::Validation("邮箱地址的域名格式无效".to_string()));
        }

        // 顶级域名必须至少为 2 个字符
        let tld = domain_parts.last().unwrap();
        if tld.len() < 2 {
            return Err(DomainError::Validation("邮箱地址的顶级域名必须至少包含 2 个字符".to_string()));
        }

        // 每个域名部分不能为空
        if domain_parts.iter().any(|part| part.is_empty()) {
            return Err(DomainError::Validation("邮箱地址的域名部分不能包含连续的点号或以点号开头/结尾".to_string()));
        }

        Ok(Email(email))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

/// 库存项值对象
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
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
