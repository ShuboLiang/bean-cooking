use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::recipe::value_objects::{RecipeIngredient, Step};
use crate::domain::recipe::events::RecipeEvent;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub difficulty: String,
    pub cooking_time_minutes: u32,
    pub servings: u32,
    pub ingredients: Vec<RecipeIngredient>,
    pub steps: Vec<Step>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Recipe {
    pub fn new(
        name: String,
        description: Option<String>,
        difficulty: String,
        cooking_time_minutes: u32,
        servings: u32,
        ingredients: Vec<RecipeIngredient>,
        steps: Vec<Step>,
        created_by: Uuid,
    ) -> Result<(Self, RecipeEvent)> {
        if name.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Recipe name cannot be empty".to_string()
            ));
        }
        if cooking_time_minutes == 0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Cooking time must be greater than 0".to_string()
            ));
        }
        if servings == 0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Servings must be greater than 0".to_string()
            ));
        }
        if ingredients.is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Recipe must have at least one ingredient".to_string()
            ));
        }
        if steps.is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Recipe must have at least one step".to_string()
            ));
        }
        let now = Utc::now();
        let recipe = Self {
            id: Uuid::new_v4(),
            name,
            description,
            difficulty,
            cooking_time_minutes,
            servings,
            ingredients,
            steps,
            created_by,
            created_at: now,
            updated_at: now,
        };
        let event = RecipeEvent::RecipeCreated { recipe_id: recipe.id };
        Ok((recipe, event))
    }
}