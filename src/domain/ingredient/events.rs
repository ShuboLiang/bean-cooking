use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::domain::ingredient::entity::Ingredient;

/// 食材领域事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IngredientEvent {
    /// 食材已创建
    IngredientCreated {
        ingredient_id: Uuid,
        user_id: Uuid,
        name: String,
    },

    /// 食材已更新
    IngredientUpdated {
        ingredient_id: Uuid,
        user_id: Uuid,
    },

    /// 食材可见性已更改
    IngredientVisibilityToggled {
        ingredient_id: Uuid,
        user_id: Uuid,
        is_public: bool,
    },

    /// 食材已删除
    IngredientDeleted {
        ingredient_id: Uuid,
        user_id: Uuid,
    },

    /// 食材快速创建并添加到库存
    IngredientQuickCreatedAndAddedToPantry {
        ingredient_id: Uuid,
        user_id: Uuid,
        ingredient_name: String,
    },
}
