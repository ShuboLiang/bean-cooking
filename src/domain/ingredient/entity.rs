use serde::{Deserialize, Serialize, Deserializer};
use utoipa::ToSchema;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::ingredient::value_objects::NutritionInfo;
use crate::domain::shared::errors::Result;
use crate::domain::shared::error_messages::ingredient;
use crate::domain::shared::validation;

/// 食材分类枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum IngredientCategory {
    /// 蔬菜类
    蔬菜,
    /// 肉类
    肉类,
    /// 海鲜类
    海鲜,
    /// 蛋奶类
    蛋奶,
    /// 调料类
    调料,
    /// 主食类
    主食,
    /// 水果类
    水果,
    /// 其他
    其他,
}

impl IngredientCategory {
    /// 获取分类的显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::蔬菜 => "蔬菜",
            Self::肉类 => "肉类",
            Self::海鲜 => "海鲜",
            Self::蛋奶 => "蛋奶",
            Self::调料 => "调料",
            Self::主食 => "主食",
            Self::水果 => "水果",
            Self::其他 => "其他",
        }
    }

    /// 从字符串解析分类（支持多种格式）
    pub fn from_str(s: &str) -> Result<Self> {
        match s.trim() {
            "蔬菜" | "vegetable" | "Vegetable" => Ok(Self::蔬菜),
            "肉类" | "meat" | "Meat" => Ok(Self::肉类),
            "海鲜" | "seafood" | "Seafood" => Ok(Self::海鲜),
            "蛋奶" | "dairy_egg" | "DairyEgg" => Ok(Self::蛋奶),
            "调料" | "seasoning" | "Seasoning" => Ok(Self::调料),
            "主食" | "staple" | "Staple" => Ok(Self::主食),
            "水果" | "fruit" | "Fruit" => Ok(Self::水果),
            "其他" | "other" | "Other" => Ok(Self::其他),
            _ => Err(crate::domain::shared::errors::DomainError::Validation(
                format!("无效的食材分类: {}", s)
            )),
        }
    }
}

// 自定义反序列化支持：兼容多种格式（中文、英文、snake_case）
impl<'de> Deserialize<'de> for IngredientCategory {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::from_str(&s).map_err(|e| serde::de::Error::custom(e.to_string()))
    }
}

/// 食材实体
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Ingredient {
    /// 食材唯一标识
    pub id: Uuid,
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: IngredientCategory,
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
        category: IngredientCategory,
        shelf_life_days: Option<u32>,
        nutrition_info: Option<NutritionInfo>,
        created_by: Uuid,
    ) -> Result<Self> {
        // 使用共享的验证函数
        validation::validate_name_not_empty(&name, ingredient::NAME_EMPTY)?;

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