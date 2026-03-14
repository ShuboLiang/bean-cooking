use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::recommendation::entity::Recommendation;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait RecommendationRepository: Send + Sync {
    async fn save(&self, recommendation: &Recommendation) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Recommendation>>;
    async fn find_by_user(&self, user_id: Uuid) -> Result<Vec<Recommendation>>;
}