use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::ingredient::entity::Ingredient;
use crate::domain::shared::errors::Result;
use crate::domain::shared::pagination::PaginationParams;

#[async_trait]
pub trait IngredientRepository: Send + Sync {
    // 基础 CRUD 操作
    async fn save(&self, ingredient: &Ingredient) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>>;
    async fn delete(&self, id: Uuid) -> Result<()>;

    // 通用查询方法
    async fn find_by_name(&self, name: &str) -> Result<Option<Ingredient>>;
    async fn find_by_category(&self, category: &str, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)>;
    async fn list_all(&self, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)>;

    // 用户隔离相关方法
    /// 查找用户可见的所有食材(用户的私有食材 + 公开食材)
    async fn find_visible_by_user(&self, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)>;

    /// 查找用户创建的所有食材(仅私有)
    async fn find_by_creator(&self, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)>;

    /// 查找所有公开食材
    async fn find_public(&self, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)>;

    /// 检查食材名称是否已存在(针对同一用户)
    async fn exists_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<bool>;

    /// 根据名称和创建者查找食材（避免加载全部后内存过滤）
    async fn find_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<Option<Ingredient>>;

    /// 按名称模糊搜索食材
    async fn search_by_name(&self, keyword: &str, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)>;
}
