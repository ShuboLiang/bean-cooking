use uuid::Uuid;
use crate::domain::shared::errors::Result;

/// 密码哈希服务接口
pub trait PasswordHasher: Send + Sync {
    /// 哈希密码
    fn hash(&self, password: &str) -> Result<String>;

    /// 验证密码
    fn verify(&self, password: &str, hash: &str) -> bool;
}

/// Token 生成服务接口
pub trait TokenGenerator: Send + Sync {
    /// 为用户生成 JWT token
    fn generate(&self, user_id: &Uuid) -> Result<String>;
}
