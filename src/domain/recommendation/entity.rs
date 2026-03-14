use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::recommendation::value_objects::{RecipeMatch, AiSuggestion};
use crate::domain::recommendation::events::RecommendationEvent;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: Uuid,
    pub user_id: Uuid,
    pub available_ingredients: Vec<Uuid>,
    pub matched_recipes: Vec<RecipeMatch>,
    pub ai_suggestions: Option<AiSuggestion>,
    pub created_at: DateTime<Utc>,
}

impl Recommendation {
    pub fn new(
        user_id: Uuid,
        available_ingredients: Vec<Uuid>,
        matched_recipes: Vec<RecipeMatch>,
        ai_suggestions: Option<AiSuggestion>,
    ) -> Result<(Self, RecommendationEvent)> {
        if available_ingredients.is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "At least one ingredient is required".to_string()
            ));
        }
        let now = Utc::now();
        let id = Uuid::new_v4();
        let recommendation = Self {
            id,
            user_id,
            available_ingredients,
            matched_recipes,
            ai_suggestions,
            created_at: now,
        };
        let event = RecommendationEvent::RecommendationGenerated {
            recommendation_id: id,
            user_id,
        };
        Ok((recommendation, event))
    }

    pub fn calculate_match_rate(&self) -> f32 {
        if self.matched_recipes.is_empty() {
            return 0.0;
        }
        let total_score: f32 = self.matched_recipes.iter().map(|m| m.match_score).sum();
        total_score / self.matched_recipes.len() as f32
    }
}