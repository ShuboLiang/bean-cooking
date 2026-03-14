use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::ingredient::entity::Ingredient;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait IngredientRepository: Send + Sync {
    async fn save(&self, ingredient: &Ingredient) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Ingredient>>;
    async fn find_by_category(&self, category: &str) -> Result<Vec<Ingredient>>;
    async fn list_all(&self) -> Result<Vec<Ingredient>>;
}