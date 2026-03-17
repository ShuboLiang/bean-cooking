use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

use crate::domain::shared::errors::{DomainError, Result};
use crate::domain::user::{
    entity::User,
    repository::UserRepository,
    value_objects::{Email, PantryItem},
};
use crate::infrastructure::persistence::entities::users;

/// 用户 Repository 实现
pub struct UserRepositoryImpl {
    db: DatabaseConnection,
}

impl UserRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// 将领域模型转换为数据库模型
    fn domain_to_db(user: &User) -> users::ActiveModel {
        users::ActiveModel {
            id: Set(user.id),
            email: Set(user.email.value().to_string()),
            username: Set(user.username.clone()),
            password_hash: Set(user.password_hash.clone()),
            created_at: Set(user.created_at),
            updated_at: Set(chrono::Utc::now()),
        }
    }

    /// 将数据库模型转换为领域模型
    fn db_to_domain(model: users::Model) -> Result<User> {
        let email = Email::new(model.email)?;
        Ok(User {
            id: model.id,
            email,
            username: model.username,
            password_hash: model.password_hash,
            pantry: Vec::new(), // Pantry items 需要单独查询
            favorite_recipes: Vec::new(), // Favorites 需要单独查询
            created_at: model.created_at,
        })
    }
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn save(&self, user: &User) -> Result<()> {
        let active_model = Self::domain_to_db(user);

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("保存用户失败: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>> {
        let result = users::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        match result {
            Some(model) => Ok(Some(Self::db_to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        let result = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        match result {
            Some(model) => Ok(Some(Self::db_to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>> {
        let result = users::Entity::find()
            .filter(users::Column::Username.eq(username))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        match result {
            Some(model) => Ok(Some(Self::db_to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn exists_by_email(&self, email: &str) -> Result<bool> {
        let result = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        Ok(result.is_some())
    }

    async fn exists_by_username(&self, username: &str) -> Result<bool> {
        let result = users::Entity::find()
            .filter(users::Column::Username.eq(username))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        Ok(result.is_some())
    }

}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn save(&self, user: &User) -> Result<()> {
        let active_model = Self::domain_to_db(user);

        active_model
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("保存用户失败: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>> {
        let result = users::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        match result {
            Some(model) => Ok(Some(Self::db_to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        let result = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        match result {
            Some(model) => Ok(Some(Self::db_to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>> {
        let result = users::Entity::find()
            .filter(users::Column::Username.eq(username))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        match result {
            Some(model) => Ok(Some(Self::db_to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn exists_by_email(&self, email: &str) -> Result<bool> {
        let result = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        Ok(result.is_some())
    }

    async fn exists_by_username(&self, username: &str) -> Result<bool> {
        let result = users::Entity::find()
            .filter(users::Column::Username.eq(username))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Database(format!("查询用户失败: {}", e)))?;

        Ok(result.is_some())
    }
}
