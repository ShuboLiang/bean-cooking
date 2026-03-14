use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::DateTime;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeMatch {
    pub recipe_id: Uuid,
    pub match_score: f32,
    pub missing_ingredients: Vec<Uuid>,
}

impl RecipeMatch {
    pub fn new(recipe_id: Uuid, match_score: f32, missing_ingredients: Vec<Uuid>) -> Result<Self> {
        if match_score < 0.0 || match_score > 1.0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Match score must be between 0 and 1".to_string()
            ));
        }
        Ok(Self {
            recipe_id,
            match_score,
            missing_ingredients,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedRecipe {
    pub name: String,
    pub description: String,
    pub ingredients: Vec<String>,
    pub estimated_time: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSuggestion {
    pub generated_recipes: Vec<GeneratedRecipe>,
    pub model_used: String,
    pub created_at: DateTime<chrono::Utc>,
}