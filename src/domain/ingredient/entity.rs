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
    pub created_by: Uuid,        // 新增: 创建者ID
    pub is_public: bool,         // 新增: 是否公开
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
        created_by: Uuid,  // 新增参数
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
            created_by,           // 新增
            is_public: false,     // 新增: 默认私有
            created_at: Utc::now(),
        })
    }

    // 可见性控制方法
    pub fn make_public(&mut self) {
        self.is_public = true;
    }

    pub fn make_private(&mut self) {
        self.is_public = false;
    }

    pub fn toggle_visibility(&mut self) -> bool {
        self.is_public = !self.is_public;
        self.is_public
    }

    // 权限检查方法
    pub fn can_view(&self, user_id: Uuid) -> bool {
        self.created_by == user_id || self.is_public
    }

    pub fn can_edit(&self, user_id: Uuid) -> bool {
        self.created_by == user_id
    }
}