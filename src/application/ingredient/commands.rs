use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 创建食材命令
#[derive(Debug, Deserialize)]
pub struct CreateIngredientCommand {
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoInput>,
    pub user_id: Uuid,
}

/// 更新食材命令
#[derive(Debug, Deserialize)]
pub struct UpdateIngredientCommand {
    pub ingredient_id: Uuid,
    pub name: Option<String>,
    pub category: Option<String>,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoInput>,
    pub user_id: Uuid,
}

/// 切换食材公开状态命令
#[derive(Debug, Deserialize)]
pub struct ToggleIngredientVisibilityCommand {
    pub ingredient_id: Uuid,
    pub is_public: bool,
    pub user_id: Uuid,
}

/// 删除食材命令
#[derive(Debug, Deserialize)]
pub struct DeleteIngredientCommand {
    pub ingredient_id: Uuid,
    pub user_id: Uuid,
}

/// 快速创建食材并添加到库存命令
#[derive(Debug, Deserialize)]
pub struct QuickCreateAndAddToPantryCommand {
    pub ingredient_name: String,
    pub category: String,
    pub amount: f64,
    pub unit: String,
    pub user_id: Uuid,
}

// 辅助类型
#[derive(Debug, Deserialize)]
pub struct NutritionInfoInput {
    pub calories_per_100g: Option<f32>,
    pub protein: Option<f32>,
    pub fat: Option<f32>,
    pub carbohydrates: Option<f32>,
}

impl From<NutritionInfoInput> for crate::domain::ingredient::value_objects::NutritionInfo {
    fn from(input: NutritionInfoInput) -> Self {
        Self {
            calories_per_100g: input.calories_per_100g.unwrap_or(0.0),
            protein: input.protein.unwrap_or(0.0),
            fat: input.fat.unwrap_or(0.0),
            carbohydrates: input.carbohydrates.unwrap_or(0.0),
        }
    }
}