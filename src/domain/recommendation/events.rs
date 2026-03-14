use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecommendationEvent {
    RecommendationGenerated { recommendation_id: Uuid, user_id: Uuid },
}