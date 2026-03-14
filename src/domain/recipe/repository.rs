use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::recipe::entity::Recipe;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait RecipeRepository: Send + Sync {
    async fn save(&self, recipe: &Recipe) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Recipe>>;
    async fn find_by_creator(&self, creator_id: Uuid) -> Result<Vec<Recipe>>;
    async fn list_all(&self) -> Result<Vec<Recipe>>;
    async fn search_by_name(&self, name: &str) -> Result<Vec<Recipe>>;
}