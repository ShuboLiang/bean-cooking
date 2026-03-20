use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

use crate::domain::shared::errors::{DomainError, Result};
use crate::domain::user::repository::PantryRepository;
use crate::domain::user::value_objects::PantryItem;
use crate::infrastructure::persistence::entities::user_pantries;

#[derive(Clone)]
pub struct PantryRepositoryImpl {
    db: DatabaseConnection,
}

impl PantryRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl PantryRepository for PantryRepositoryImpl {
    async fn save(&self, user_id: Uuid, item: &PantryItem) -> Result<()> {
        // 检查该用户+食材的库存是否已存在
        let existing = user_pantries::Entity::find()
            .filter(user_pantries::Column::UserId.eq(user_id.to_string()))
            .filter(user_pantries::Column::IngredientId.eq(item.ingredient_id.to_string()))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询库存失败: {}", e)))?;

        if let Some(model) = existing {
            // Update: accumulate amount
            let current_amount: f32 = model.amount.to_string().parse().unwrap_or(0.0);
            let new_amount = current_amount + item.amount;
            let mut active_model: user_pantries::ActiveModel = model.into();
            active_model.amount = Set(
                sea_orm::prelude::Decimal::from_f32_retain(new_amount)
                    .unwrap_or_else(|| sea_orm::prelude::Decimal::from(0)),
            );
            active_model.unit = Set(item.unit.clone());
            if let Some(expires_at) = item.expires_at {
                active_model.expires_at = Set(Some(expires_at));
            }
            active_model
                .update(&self.db)
                .await
                .map_err(|e| DomainError::Database(format!("更新库存失败: {}", e)))?;
        } else {
            // Insert new pantry item
            let new_item = user_pantries::ActiveModel {
                id: Set(Uuid::new_v4().to_string()),
                user_id: Set(user_id.to_string()),
                ingredient_id: Set(item.ingredient_id.to_string()),
                amount: Set(
                    sea_orm::prelude::Decimal::from_f32_retain(item.amount)
                        .unwrap_or_else(|| sea_orm::prelude::Decimal::from(0)),
                ),
                unit: Set(item.unit.clone()),
                expires_at: Set(item.expires_at),
                created_at: Set(chrono::Utc::now()),
            };
            new_item
                .insert(&self.db)
                .await
                .map_err(|e| DomainError::Database(format!("创建库存失败: {}", e)))?;
        }

        Ok(())
    }

    async fn delete(&self, user_id: Uuid, ingredient_id: Uuid) -> Result<()> {
        user_pantries::Entity::delete_many()
            .filter(user_pantries::Column::UserId.eq(user_id.to_string()))
            .filter(user_pantries::Column::IngredientId.eq(ingredient_id.to_string()))
            .exec(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("删除库存失败: {}", e)))?;

        Ok(())
    }

    async fn find_by_user(&self, user_id: Uuid) -> Result<Vec<PantryItem>> {
        let results = user_pantries::Entity::find()
            .filter(user_pantries::Column::UserId.eq(user_id.to_string()))
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询库存失败: {}", e)))?;

        Ok(results
            .into_iter()
            .map(|model| {
                let amount: f32 = model.amount.to_string().parse().unwrap_or(0.0);
                PantryItem {
                    ingredient_id: model.ingredient_id.parse().unwrap_or_else(|_| Uuid::nil()),
                    amount,
                    unit: model.unit,
                    expires_at: model.expires_at,
                }
            })
            .collect())
    }
}
