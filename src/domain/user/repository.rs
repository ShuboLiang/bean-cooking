use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::user::entity::User;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn exists_by_email(&self, email: &str) -> Result<bool>;
    async fn exists_by_username(&self, username: &str) -> Result<bool>;
}

/// 库存仓库 trait
#[async_trait]
pub trait PantryRepository: Send + Sync {
    /// 保存 pantry 项（新增或更新数量）
    async fn save(&self, user_id: Uuid, item: &crate::domain::user::value_objects::PantryItem) -> Result<()>;
    /// 删除 pantry 项
    async fn delete(&self, user_id: Uuid, ingredient_id: Uuid) -> Result<()>;
    /// 查找用户的 pantry 项
    async fn find_by_user(&self, user_id: Uuid) -> Result<Vec<crate::domain::user::value_objects::PantryItem>>;
}
