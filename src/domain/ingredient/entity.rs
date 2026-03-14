use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::ingredient::value_objects::NutritionInfo;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfo>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IngredientCategory {
    蔬菜,
    肉类,
    海鲜,
    蛋奶,
    调料,
    主食,
    水果,
    其他,
}

impl Ingredient {
    pub fn new(
        name: String,
        category: String,
        shelf_life_days: Option<u32>,
        nutrition_info: Option<NutritionInfo>,
    ) -> Result<Self> {
        if name.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Ingredient name cannot be empty".to_string()
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            category,
            shelf_life_days,
            nutrition_info,
            created_at: Utc::now(),
        })
    }
}