use crate::application::ingredient::commands::QuickCreateAndAddToPantryCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::user::value_objects::PantryItem;
use crate::domain::shared::errors::{DomainError, Result};
use crate::domain::shared::pagination::PaginationParams;
use uuid::Uuid;

pub struct QuickCreateAndAddToPantryUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> QuickCreateAndAddToPantryUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: QuickCreateAndAddToPantryCommand,
    ) -> Result<(Ingredient, PantryItem, IngredientEvent)> {
        // 1. 检查同用户是否已存在同名食材
        let name_exists = self
            .ingredient_repository
            .exists_by_name_and_creator(&cmd.ingredient_name, cmd.user_id)
            .await?;

        // 2. 如果食材已存在，返回现有食材
        if name_exists {
            // 查找现有食材
            let existing_ingredient = self
                .find_by_name_and_creator(&cmd.ingredient_name, cmd.user_id)
                .await?
                .ok_or_else(|| {
                    DomainError::NotFound(format!(
                        "食材 '{}' 不存在",
                        cmd.ingredient_name
                    ))
                })?;

            // 创建 pantry item
            let pantry_item = PantryItem::new(
                existing_ingredient.id,
                cmd.amount as f32,
                cmd.unit.clone(),
                None, // 快速创建不设置过期时间
            )?;

            // 发布事件
            let event = IngredientEvent::IngredientQuickCreatedAndAddedToPantry {
                ingredient_id: existing_ingredient.id,
                user_id: cmd.user_id,
                ingredient_name: cmd.ingredient_name.clone(),
            };

            return Ok((existing_ingredient, pantry_item, event));
        }

        // 3. 如果食材不存在，创建新食材
        let ingredient = Ingredient::new(
            cmd.ingredient_name.clone(),
            cmd.category,
            None, // 快速创建不设置保质期
            None, // 快速创建不设置营养信息
            cmd.user_id,
        )?;

        // 4. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 5. 创建 pantry item
        let pantry_item = PantryItem::new(
            ingredient.id,
            cmd.amount as f32,
            cmd.unit.clone(),
            None, // 快速创建不设置过期时间
        )?;

        // 6. 发布领域事件
        let event = IngredientEvent::IngredientQuickCreatedAndAddedToPantry {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
            ingredient_name: ingredient.name.clone(),
        };

        Ok((ingredient, pantry_item, event))
    }

    /// 辅助方法：根据名称和创建者查找食材
    async fn find_by_name_and_creator(
        &self,
        name: &str,
        user_id: Uuid,
    ) -> Result<Option<Ingredient>> {
        // 获取用户的所有食材
        let user_ingredients = self
            .ingredient_repository
            .find_by_creator(user_id, &PaginationParams::default())
            .await?
            .0;

        // 查找匹配名称的食材
        Ok(user_ingredients
            .into_iter()
            .find(|ing| ing.name == name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ingredient::repository::IngredientRepository;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    // Mock repository for testing
    struct MockIngredientRepository {
        ingredients: Arc<RwLock<Vec<Ingredient>>>,
    }

    impl MockIngredientRepository {
        fn new() -> Self {
            Self {
                ingredients: Arc::new(RwLock::new(Vec::new())),
            }
        }

        async fn add_ingredient(&self, ingredient: Ingredient) {
            self.ingredients.write().await.push(ingredient);
        }
    }

    #[async_trait::async_trait]
    impl IngredientRepository for MockIngredientRepository {
        async fn save(&self, ingredient: &Ingredient) -> Result<()> {
            // 检查是否已存在
            let mut ingredients = self.ingredients.write().await;
            if let Some(existing) = ingredients.iter().position(|ing| ing.id == ingredient.id) {
                ingredients[existing] = ingredient.clone();
            } else {
                ingredients.push(ingredient.clone());
            }
            Ok(())
        }

        async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>> {
            let ingredients = self.ingredients.read().await;
            Ok(ingredients.iter().find(|ing| ing.id == id).cloned())
        }

        async fn delete(&self, _id: Uuid) -> Result<()> {
            Ok(())
        }

        async fn find_by_name(&self, _name: &str) -> Result<Option<Ingredient>> {
            Ok(None)
        }

        async fn find_by_category(&self, _category: &str, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
            Ok((Vec::new(), 0))
        }

        async fn list_all(&self, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
            let ingredients = self.ingredients.read().await;
            let all = ingredients.clone();
            let total = all.len() as u64;
            Ok((all, total))
        }

        async fn find_visible_by_user(&self, _user_id: Uuid, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
            Ok((Vec::new(), 0))
        }

        async fn find_by_creator(&self, user_id: Uuid, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
            let ingredients = self.ingredients.read().await;
            let filtered: Vec<Ingredient> = ingredients
                .iter()
                .filter(|ing| ing.created_by == user_id)
                .cloned()
                .collect();
            let total = filtered.len() as u64;
            Ok((filtered, total))
        }

        async fn find_public(&self, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
            Ok((Vec::new(), 0))
        }

        async fn exists_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<bool> {
            let ingredients = self.ingredients.read().await;
            Ok(ingredients
                .iter()
                .any(|ing| ing.name == name && ing.created_by == user_id))
        }
    }

    #[tokio::test]
    async fn test_quick_create_existing_ingredient() {
        // Arrange
        let user_id = Uuid::new_v4();
        let repo = MockIngredientRepository::new();

        // 创建已存在的食材
        let existing_ingredient = Ingredient::new(
            "Tomato".to_string(),
            "Vegetable".to_string(),
            Some(7),
            None,
            user_id,
        )
        .unwrap();
        repo.add_ingredient(existing_ingredient.clone()).await;

        let use_case = QuickCreateAndAddToPantryUseCase::new(repo);
        let cmd = QuickCreateAndAddToPantryCommand {
            ingredient_name: "Tomato".to_string(),
            category: "Vegetable".to_string(),
            amount: 2.0,
            unit: "kg".to_string(),
            user_id,
        };

        // Act
        let result = use_case.execute(cmd).await;

        // Assert
        assert!(result.is_ok());
        let (ingredient, pantry_item, event) = result.unwrap();

        assert_eq!(ingredient.name, "Tomato");
        assert_eq!(ingredient.id, existing_ingredient.id);
        assert_eq!(pantry_item.amount, 2.0);
        assert_eq!(pantry_item.unit, "kg");

        match event {
            IngredientEvent::IngredientQuickCreatedAndAddedToPantry {
                ingredient_id,
                user_id: event_user_id,
                ingredient_name,
            } => {
                assert_eq!(ingredient_id, existing_ingredient.id);
                assert_eq!(event_user_id, user_id);
                assert_eq!(ingredient_name, "Tomato");
            }
            _ => panic!("Expected IngredientQuickCreatedAndAddedToPantry event"),
        }
    }

    #[tokio::test]
    async fn test_quick_create_new_ingredient() {
        // Arrange
        let user_id = Uuid::new_v4();
        let repo = MockIngredientRepository::new();
        let use_case = QuickCreateAndAddToPantryUseCase::new(repo);

        let cmd = QuickCreateAndAddToPantryCommand {
            ingredient_name: "Onion".to_string(),
            category: "Vegetable".to_string(),
            amount: 1.5,
            unit: "kg".to_string(),
            user_id,
        };

        // Act
        let result = use_case.execute(cmd).await;

        // Assert
        assert!(result.is_ok());
        let (ingredient, pantry_item, event) = result.unwrap();

        assert_eq!(ingredient.name, "Onion");
        assert_eq!(ingredient.category, "Vegetable");
        assert_eq!(pantry_item.amount, 1.5);
        assert_eq!(pantry_item.unit, "kg");
        assert!(pantry_item.expires_at.is_none());

        match event {
            IngredientEvent::IngredientQuickCreatedAndAddedToPantry {
                ingredient_id,
                user_id: event_user_id,
                ingredient_name,
            } => {
                assert_eq!(ingredient_id, ingredient.id);
                assert_eq!(event_user_id, user_id);
                assert_eq!(ingredient_name, "Onion");
            }
            _ => panic!("Expected IngredientQuickCreatedAndAddedToPantry event"),
        }
    }

    #[tokio::test]
    async fn test_quick_create_empty_name_fails() {
        // Arrange
        let user_id = Uuid::new_v4();
        let repo = MockIngredientRepository::new();
        let use_case = QuickCreateAndAddToPantryUseCase::new(repo);

        let cmd = QuickCreateAndAddToPantryCommand {
            ingredient_name: "   ".to_string(), // 仅包含空格
            category: "Vegetable".to_string(),
            amount: 1.0,
            unit: "kg".to_string(),
            user_id,
        };

        // Act
        let result = use_case.execute(cmd).await;

        // Assert
        assert!(result.is_err());
        match result {
            Err(DomainError::Validation(msg)) => {
                assert!(msg.contains("name cannot be empty"));
            }
            _ => panic!("Expected validation error for empty name"),
        }
    }

    #[tokio::test]
    async fn test_quick_create_zero_amount_fails() {
        // Arrange
        let user_id = Uuid::new_v4();
        let repo = MockIngredientRepository::new();
        let use_case = QuickCreateAndAddToPantryUseCase::new(repo);

        let cmd = QuickCreateAndAddToPantryCommand {
            ingredient_name: "Tomato".to_string(),
            category: "Vegetable".to_string(),
            amount: 0.0, // 无效金额
            unit: "kg".to_string(),
            user_id,
        };

        // Act
        let result = use_case.execute(cmd).await;

        // Assert
        assert!(result.is_err());
        match result {
            Err(DomainError::Validation(msg)) => {
                assert!(msg.contains("Amount must be positive"));
            }
            _ => panic!("Expected validation error for zero amount"),
        }
    }
}
