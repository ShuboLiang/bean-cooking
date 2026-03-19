use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 查询用户可见食材列表
#[derive(Debug, Deserialize)]
pub struct GetVisibleIngredientsQuery {
    pub user_id: Uuid,
    pub include_public: bool,
}

/// 查询用户创建的食材列表
#[derive(Debug, Deserialize)]
pub struct GetUserIngredientsQuery {
    pub user_id: Uuid,
}

/// 查询单个食材详情
#[derive(Debug, Deserialize)]
pub struct GetIngredientDetailQuery {
    pub ingredient_id: Uuid,
    pub user_id: Uuid,
}

/// 食材摘要响应
#[derive(Debug, Serialize)]
pub struct IngredientSummary {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub is_public: bool,
    pub is_owner: bool,
}

/// 食材详情响应
#[derive(Debug, Serialize)]
pub struct IngredientDetailResponse {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoOutput>,
    pub is_public: bool,
    pub created_by: Uuid,
    pub is_owner: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct NutritionInfoOutput {
    pub calories_per_100g: f32,
    pub protein: f32,
    pub fat: f32,
    pub carbohydrates: f32,
}

impl From<crate::domain::ingredient::entity::Ingredient> for IngredientSummary {
    fn from(ingredient: crate::domain::ingredient::entity::Ingredient) -> Self {
        Self {
            id: ingredient.id,
            name: ingredient.name,
            category: ingredient.category.display_name().to_string(),
            is_public: ingredient.is_public,
            is_owner: false, // 需要在用例中设置
        }
    }
}

impl From<crate::domain::ingredient::entity::Ingredient> for IngredientDetailResponse {
    fn from(ingredient: crate::domain::ingredient::entity::Ingredient) -> Self {
        Self {
            id: ingredient.id,
            name: ingredient.name,
            category: ingredient.category.display_name().to_string(),
            shelf_life_days: ingredient.shelf_life_days,
            nutrition_info: ingredient.nutrition_info.map(|ni| NutritionInfoOutput {
                calories_per_100g: ni.calories_per_100g,
                protein: ni.protein,
                fat: ni.fat,
                carbohydrates: ni.carbohydrates,
            }),
            is_public: ingredient.is_public,
            created_by: ingredient.created_by,
            is_owner: false, // 需要在用例中设置
            created_at: ingredient.created_at,
        }
    }
}