use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::ingredient::value_objects::NutritionInfo;
use crate::domain::shared::errors::Result;

/// 食材实体
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Ingredient {
    /// 食材唯一标识
    pub id: Uuid,
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: String,
    /// 保质期（天）
    pub shelf_life_days: Option<u32>,
    /// 营养信息
    pub nutrition_info: Option<NutritionInfo>,
    /// 创建者ID
    pub created_by: Uuid,
    /// 是否公开
    pub is_public: bool,
    /// 创建时间
    pub created_at: DateTime<Utc>,
}

/// 食材分类枚举
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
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
    /// Creates a new ingredient with the specified properties.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the ingredient (must not be empty after trimming)
    /// * `category` - The category classification for the ingredient
    /// * `shelf_life_days` - Optional shelf life duration in days
    /// * `nutrition_info` - Optional nutritional information
    /// * `created_by` - The ID of the user creating this ingredient
    ///
    /// # Returns
    ///
    /// Returns `Ok(Ingredient)` if validation passes, or `Err(DomainError)` otherwise.
    ///
    /// # Errors
    ///
    /// Returns `DomainError::Validation` if the name is empty or contains only whitespace.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use uuid::Uuid;
    ///
    /// let user_id = Uuid::new_v4();
    /// let ingredient = Ingredient::new(
    ///     "Tomato".to_string(),
    ///     "Vegetable".to_string(),
    ///     Some(7),
    ///     None,
    ///     user_id,
    /// )?;
    /// ```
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
    /// Marks the ingredient as publicly visible.
    ///
    /// This method allows the ingredient to be viewed by all users, not just the creator.
    /// Once marked as public, the ingredient can be accessed by anyone through `can_view`.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let mut ingredient = /* ... */;
    /// ingredient.make_public();
    /// assert!(ingredient.is_public);
    /// ```
    pub fn make_public(&mut self) {
        self.is_public = true;
    }

    /// Marks the ingredient as privately visible.
    ///
    /// This method restricts ingredient visibility to only the creator user.
    /// Once marked as private, only the creator can view and edit the ingredient.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let mut ingredient = /* ... */;
    /// ingredient.make_private();
    /// assert!(!ingredient.is_public);
    /// ```
    pub fn make_private(&mut self) {
        self.is_public = false;
    }

    /// Toggles the visibility status of the ingredient.
    ///
    /// This method switches the ingredient's visibility between public and private.
    ///
    /// # Returns
    ///
    /// Returns the new visibility state:
    /// - `true` if the ingredient is now public
    /// - `false` if the ingredient is now private
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let mut ingredient = /* ... */;
    /// let new_state = ingredient.toggle_visibility();
    /// // If was private, now public (returns true)
    /// // If was public, now private (returns false)
    /// ```
    pub fn toggle_visibility(&mut self) -> bool {
        self.is_public = !self.is_public;
        self.is_public
    }

    // 权限检查方法
    /// Checks if a user can view this ingredient.
    ///
    /// A user can view an ingredient if either:
    /// - They are the creator of the ingredient
    /// - The ingredient is marked as public
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user to check access for
    ///
    /// # Returns
    ///
    /// - `true` if the user can view this ingredient
    /// - `false` if the user cannot view this ingredient
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let ingredient = /* ... */;
    /// let creator_id = ingredient.created_by;
    /// let other_id = Uuid::new_v4();
    ///
    /// // Creator can always view
    /// assert!(ingredient.can_view(creator_id));
    ///
    /// // Others can view only if public
    /// if ingredient.is_public {
    ///     assert!(ingredient.can_view(other_id));
    /// }
    /// ```
    pub fn can_view(&self, user_id: Uuid) -> bool {
        self.created_by == user_id || self.is_public
    }

    /// Checks if a user can edit this ingredient.
    ///
    /// Only the creator of the ingredient can edit it.
    /// Public visibility does not grant edit permissions.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user to check edit permissions for
    ///
    /// # Returns
    ///
    /// - `true` if the user is the creator and can edit this ingredient
    /// - `false` if the user is not the creator and cannot edit
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let ingredient = /* ... */;
    /// let creator_id = ingredient.created_by;
    /// let other_id = Uuid::new_v4();
    ///
    /// // Only creator can edit
    /// assert!(ingredient.can_edit(creator_id));
    /// assert!(!ingredient.can_edit(other_id));
    /// ```
    pub fn can_edit(&self, user_id: Uuid) -> bool {
        self.created_by == user_id
    }
}