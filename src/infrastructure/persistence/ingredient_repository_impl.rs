use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use uuid::Uuid;

use crate::domain::ingredient::{
    entity::{Ingredient, IngredientCategory},
    repository::IngredientRepository,
    value_objects::NutritionInfo,
};
use crate::domain::shared::errors::{DomainError, Result};
use crate::domain::shared::pagination::PaginationParams;
use crate::infrastructure::persistence::entities::ingredients;

/// 食材 Repository 实现
#[derive(Clone)]
pub struct IngredientRepositoryImpl {
    db: DatabaseConnection,
}

impl IngredientRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// 辅助函数：安全地将 Decimal 转换为 f32
    #[inline]
    fn decimal_to_f32(d: &sea_orm::prelude::Decimal) -> f32 {
        // 通过字符串转换，避免引入 num_traits 依赖
        d.to_string().parse().unwrap_or_else(|e| {
            tracing::warn!("Decimal 值 {} 转 f32 失败: {}, 使用 0.0 代替", d, e);
            0.0
        })
    }

    /// 辅助函数：将 Option<Decimal> 转换为 Option<f32>
    #[inline]
    fn decimal_to_f32_opt(d: Option<sea_orm::prelude::Decimal>) -> Option<f32> {
        d.as_ref().map(|d| Self::decimal_to_f32(d))
    }

    /// 辅助函数：将 Option<Decimal> 转换为 f32（默认 0.0）
    #[inline]
    fn decimal_to_f32_unwrap(d: Option<sea_orm::prelude::Decimal>) -> f32 {
        Self::decimal_to_f32_opt(d).unwrap_or(0.0)
    }

    /// 将领域模型转换为数据库模型
    fn domain_to_db(ingredient: &Ingredient) -> ingredients::ActiveModel {
        // 安全转换 f32 到 Decimal（使用 from_f32_retain 避免精度丢失）
        let to_decimal = |value: f32| -> Option<sea_orm::prelude::Decimal> {
            sea_orm::prelude::Decimal::from_f32_retain(value)
        };

        ingredients::ActiveModel {
            id: Set(ingredient.id.to_string()),
            name: Set(ingredient.name.clone()),
            category: Set(ingredient.category.display_name().to_string()),
            shelf_life_days: Set(ingredient.shelf_life_days.map(|d| d as i32)),
            calories_per_100g: Set(ingredient.nutrition_info.as_ref().and_then(|n| to_decimal(n.calories_per_100g))),
            protein: Set(ingredient.nutrition_info.as_ref().and_then(|n| to_decimal(n.protein))),
            fat: Set(ingredient.nutrition_info.as_ref().and_then(|n| to_decimal(n.fat))),
            carbohydrates: Set(ingredient.nutrition_info.as_ref().and_then(|n| to_decimal(n.carbohydrates))),
            created_at: Set(ingredient.created_at),
            created_by: Set(ingredient.created_by.to_string()),
            is_public: Set(ingredient.is_public),
        }
    }

    /// 将数据库模型转换为领域模型
    fn db_to_domain(model: ingredients::Model) -> Ingredient {
        let nutrition_info = if model.calories_per_100g.is_some() {
            Some(NutritionInfo {
                calories_per_100g: Self::decimal_to_f32_unwrap(model.calories_per_100g),
                protein: Self::decimal_to_f32_unwrap(model.protein),
                fat: Self::decimal_to_f32_unwrap(model.fat),
                carbohydrates: Self::decimal_to_f32_unwrap(model.carbohydrates),
            })
        } else {
            None
        };

        // 将字符串转换为 IngredientCategory 枚举
        let category = IngredientCategory::from_str(&model.category)
            .unwrap_or_else(|_| {
                tracing::warn!("无效的食材分类: {}, 使用默认值", model.category);
                IngredientCategory::其他
            });

        Ingredient {
            id: model.id.parse().unwrap_or_else(|_| Uuid::nil()),
            name: model.name,
            category,
            shelf_life_days: model.shelf_life_days.map(|d| d as u32),
            nutrition_info,
            created_at: model.created_at,
            created_by: model.created_by.parse().unwrap_or_else(|_| Uuid::nil()),
            is_public: model.is_public,
        }
    }

    /// 执行分页查询，返回 (数据列表, 总数)
    async fn paginate_query(
        &self,
        query: sea_orm::Select<ingredients::Entity>,
        pagination: &PaginationParams,
    ) -> Result<(Vec<Ingredient>, u64)> {
        let total = query
            .clone()
            .count(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材总数失败: {}", e)))?;

        let results = query
            .order_by_asc(ingredients::Column::Name)
            .offset(Some(pagination.offset() as u64))
            .limit(Some(pagination.limit() as u64))
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok((results.into_iter().map(Self::db_to_domain).collect(), total))
    }
}

#[async_trait]
impl IngredientRepository for IngredientRepositoryImpl {
    async fn save(&self, ingredient: &Ingredient) -> Result<()> {
        let active_model = Self::domain_to_db(ingredient);

        // 检查记录是否已存在，选择使用 update 或 insert
        let exists = ingredients::Entity::find_by_id(ingredient.id.to_string())
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("检查食材存在性失败: {}", e)))?
            .is_some();

        if exists {
            // 使用 update 更新已存在的记录
            active_model
                .update(&self.db)
                .await
                .map_err(|e| DomainError::Database(format!("更新食材失败: {}", e)))?;
        } else {
            // 使用 insert 插入新记录
            active_model
                .insert(&self.db)
                .await
                .map_err(|e| DomainError::Database(format!("创建食材失败: {}", e)))?;
        }

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>> {
        let result = ingredients::Entity::find_by_id(id.to_string())
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok(result.map(Self::db_to_domain))
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        ingredients::Entity::delete_by_id(id.to_string())
            .exec(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("删除食材失败: {}", e)))?;

        Ok(())
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Ingredient>> {
        let result = ingredients::Entity::find()
            .filter(ingredients::Column::Name.eq(name))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok(result.map(Self::db_to_domain))
    }

    async fn find_by_category(&self, category: &str, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find()
            .filter(ingredients::Column::Category.eq(category));

        self.paginate_query(query, pagination).await
    }

    async fn list_all(&self, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find();
        self.paginate_query(query, pagination).await
    }

    async fn find_visible_by_user(&self, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find()
            .filter(
                ingredients::Column::CreatedBy
                    .eq(user_id.to_string())
                    .or(ingredients::Column::IsPublic.eq(true)),
            );

        self.paginate_query(query, pagination).await
    }

    async fn find_by_creator(&self, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find()
            .filter(ingredients::Column::CreatedBy.eq(user_id.to_string()));

        self.paginate_query(query, pagination).await
    }

    async fn find_public(&self, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find()
            .filter(ingredients::Column::IsPublic.eq(true));

        self.paginate_query(query, pagination).await
    }

    async fn exists_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<bool> {
        let result = ingredients::Entity::find()
            .filter(ingredients::Column::Name.eq(name))
            .filter(ingredients::Column::CreatedBy.eq(user_id.to_string()))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok(result.is_some())
    }

    async fn find_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<Option<Ingredient>> {
        let result = ingredients::Entity::find()
            .filter(ingredients::Column::Name.eq(name))
            .filter(ingredients::Column::CreatedBy.eq(user_id.to_string()))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok(result.map(Self::db_to_domain))
    }

    async fn search_by_name(&self, keyword: &str, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find()
            .filter(ingredients::Column::Name.contains(keyword))
            .filter(
                ingredients::Column::CreatedBy.eq(user_id.to_string())
                    .or(ingredients::Column::IsPublic.eq(true)),
            );

        self.paginate_query(query, pagination).await
    }
}
