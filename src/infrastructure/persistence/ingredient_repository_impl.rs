use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use uuid::Uuid;

use crate::domain::ingredient::{
    entity::Ingredient,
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

    /// 将领域模型转换为数据库模型
    fn domain_to_db(ingredient: &Ingredient) -> ingredients::ActiveModel {
        ingredients::ActiveModel {
            id: Set(ingredient.id),
            name: Set(ingredient.name.clone()),
            category: Set(ingredient.category.clone()),
            shelf_life_days: Set(ingredient.shelf_life_days.map(|d| d as i32)),
            calories_per_100g: Set(ingredient.nutrition_info.as_ref().map(|n| {
                sea_orm::prelude::Decimal::from_f32_retain(n.calories_per_100g).unwrap_or_default()
            })),
            protein: Set(ingredient.nutrition_info.as_ref().map(|n| {
                sea_orm::prelude::Decimal::from_f32_retain(n.protein).unwrap_or_default()
            })),
            fat: Set(ingredient.nutrition_info.as_ref().map(|n| {
                sea_orm::prelude::Decimal::from_f32_retain(n.fat).unwrap_or_default()
            })),
            carbohydrates: Set(ingredient.nutrition_info.as_ref().map(|n| {
                sea_orm::prelude::Decimal::from_f32_retain(n.carbohydrates).unwrap_or_default()
            })),
            created_at: Set(ingredient.created_at),
            created_by: Set(ingredient.created_by),
            is_public: Set(ingredient.is_public),
        }
    }

    /// 将数据库模型转换为领域模型
    fn db_to_domain(model: ingredients::Model) -> Ingredient {
        let nutrition_info = if model.calories_per_100g.is_some() {
            Some(NutritionInfo {
                calories_per_100g: model
                    .calories_per_100g
                    .map(|d| d.to_string().parse().unwrap_or(0.0))
                    .unwrap_or(0.0),
                protein: model
                    .protein
                    .map(|d| d.to_string().parse().unwrap_or(0.0))
                    .unwrap_or(0.0),
                fat: model.fat.map(|d| d.to_string().parse().unwrap_or(0.0)).unwrap_or(0.0),
                carbohydrates: model
                    .carbohydrates
                    .map(|d| d.to_string().parse().unwrap_or(0.0))
                    .unwrap_or(0.0),
            })
        } else {
            None
        };

        Ingredient {
            id: model.id,
            name: model.name,
            category: model.category,
            shelf_life_days: model.shelf_life_days.map(|d| d as u32),
            nutrition_info,
            created_at: model.created_at,
            created_by: model.created_by,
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

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("保存食材失败: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>> {
        let result = ingredients::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok(result.map(Self::db_to_domain))
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        ingredients::Entity::delete_by_id(id)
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
                    .eq(user_id)
                    .or(ingredients::Column::IsPublic.eq(true)),
            );

        self.paginate_query(query, pagination).await
    }

    async fn find_by_creator(&self, user_id: Uuid, pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        let query = ingredients::Entity::find()
            .filter(ingredients::Column::CreatedBy.eq(user_id));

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
            .filter(ingredients::Column::CreatedBy.eq(user_id))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询食材失败: {}", e)))?;

        Ok(result.is_some())
    }
}
