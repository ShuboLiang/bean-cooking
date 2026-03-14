use serde::{Deserialize, Serialize};
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NutritionInfo {
    pub calories_per_100g: f32,
    pub protein: f32,
    pub fat: f32,
    pub carbohydrates: f32,
}

impl NutritionInfo {
    pub fn new(
        calories_per_100g: f32,
        protein: f32,
        fat: f32,
        carbohydrates: f32,
    ) -> Result<Self> {
        if calories_per_100g < 0.0 || protein < 0.0 || fat < 0.0 || carbohydrates < 0.0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Nutrition values cannot be negative".to_string()
            ));
        }
        Ok(Self {
            calories_per_100g,
            protein,
            fat,
            carbohydrates,
        })
    }
}