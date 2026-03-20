use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;

use crate::domain::recipe::{
    entity::Recipe,
    repository::RecipeRepository,
};
use crate::domain::shared::errors::{DomainError, Result};
use crate::infrastructure::persistence::entities::recipes;

/// 菜谱 Repository 实现
pub struct RecipeRepositoryImpl {
    db: DatabaseConnection,
}

impl RecipeRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// 将领域模型转换为数据库模型
    fn domain_to_db(recipe: &Recipe) -> recipes::ActiveModel {
        recipes::ActiveModel {
            id: Set(recipe.id.to_string()),
            name: Set(recipe.name.clone()),
            description: Set(recipe.description.clone()),
            difficulty: Set(recipe.difficulty.clone()),
            cooking_time_minutes: Set(recipe.cooking_time_minutes as i32),
            servings: Set(recipe.servings as i32),
            created_by: Set(recipe.created_by.to_string()),
            created_at: Set(recipe.created_at),
            updated_at: Set(recipe.updated_at),
        }
    }

    /// 将数据库模型转换为领域模型
    fn db_to_domain(model: recipes::Model) -> Recipe {
        Recipe {
            id: model.id.parse().unwrap_or_else(|_| uuid::Uuid::nil()),
            name: model.name,
            description: model.description,
            difficulty: model.difficulty,
            cooking_time_minutes: model.cooking_time_minutes as u32,
            servings: model.servings as u32,
            ingredients: Vec::new(),
            steps: Vec::new(),
            created_by: model.created_by.parse().unwrap_or_else(|_| uuid::Uuid::nil()),
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[async_trait]
impl RecipeRepository for RecipeRepositoryImpl {
    async fn save(&self, recipe: &Recipe) -> Result<()> {
        let active_model = Self::domain_to_db(recipe);

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("保存菜谱失败: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Recipe>> {
        let result = recipes::Entity::find_by_id(id.to_string())
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询菜谱失败: {}", e)))?;

        Ok(result.map(Self::db_to_domain))
    }

    async fn find_by_creator(&self, creator_id: Uuid) -> Result<Vec<Recipe>> {
        let results = recipes::Entity::find()
            .filter(recipes::Column::CreatedBy.eq(creator_id.to_string()))
            .order_by_desc(recipes::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询菜谱失败: {}", e)))?;

        Ok(results.into_iter().map(Self::db_to_domain).collect())
    }

    async fn list_all(&self) -> Result<Vec<Recipe>> {
        let results = recipes::Entity::find()
            .order_by_desc(recipes::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询菜谱失败: {}", e)))?;

        Ok(results.into_iter().map(Self::db_to_domain).collect())
    }

    async fn search_by_name(&self, name: &str) -> Result<Vec<Recipe>> {
        let results = recipes::Entity::find()
            .filter(recipes::Column::Name.contains(name))
            .order_by_desc(recipes::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询菜谱失败: {}", e)))?;

        Ok(results.into_iter().map(Self::db_to_domain).collect())
    }
}
