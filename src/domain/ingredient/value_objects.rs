use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::domain::shared::errors::Result;

/// 营养信息
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NutritionInfo {
    /// 每100克热量（千卡）
    pub calories_per_100g: f32,
    /// 蛋白质（克）
    pub protein: f32,
    /// 脂肪（克）
    pub fat: f32,
    /// 碳水化合物（克）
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