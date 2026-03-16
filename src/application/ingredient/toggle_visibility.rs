use crate::application::ingredient::commands::ToggleIngredientVisibilityCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct ToggleIngredientVisibilityUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> ToggleIngredientVisibilityUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: ToggleIngredientVisibilityCommand,
    ) -> Result<(Ingredient, IngredientEvent)> {
        // 1. 查找现有食材
        let mut ingredient = self.ingredient_repository
            .find_by_id(cmd.ingredient_id)
            .await?
            .ok_or(DomainError::NotFound("食材不存在".to_string()))?;

        // 2. 验证权限
        if !ingredient.can_edit(cmd.user_id) {
            return Err(DomainError::Forbidden(
                "无权修改此食材".to_string()
            ));
        }

        // 3. 切换可见性
        if cmd.is_public {
            ingredient.make_public();
        } else {
            ingredient.make_private();
        }

        // 4. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 5. 发布领域事件
        let event = IngredientEvent::IngredientVisibilityToggled {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
            is_public: ingredient.is_public,
        };

        Ok((ingredient, event))
    }
}