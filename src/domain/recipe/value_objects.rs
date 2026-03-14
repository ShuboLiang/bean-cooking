use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeIngredient {
    pub ingredient_id: Uuid,
    pub amount: f32,
    pub unit: String,
    pub optional: bool,
}

impl RecipeIngredient {
    pub fn new(ingredient_id: Uuid, amount: f32, unit: String, optional: bool) -> Result<Self> {
        if amount <= 0.0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Amount must be positive".to_string()
            ));
        }
        Ok(Self {
            ingredient_id,
            amount,
            unit,
            optional,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub order: u32,
    pub instruction: String,
    pub duration_minutes: Option<u32>,
}

impl Step {
    pub fn new(order: u32, instruction: String, duration_minutes: Option<u32>) -> Result<Self> {
        if instruction.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Step instruction cannot be empty".to_string()
            ));
        }
        Ok(Self {
            order,
            instruction,
            duration_minutes,
        })
    }
}