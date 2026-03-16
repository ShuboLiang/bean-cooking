use crate::application::ingredient::commands::DeleteIngredientCommand;
use crate::domain::ingredient::{
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct DeleteIngredientUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> DeleteIngredientUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: DeleteIngredientCommand,
    ) -> Result<IngredientEvent> {
        // 1. 查找现有食材
        let ingredient = self.ingredient_repository
            .find_by_id(cmd.ingredient_id)
            .await?
            .ok_or(DomainError::NotFound("食材不存在".to_string()))?;

        // 2. 验证权限
        if !ingredient.can_edit(cmd.user_id) {
            return Err(DomainError::Forbidden(
                "无权删除此食材".to_string()
            ));
        }

        // 3. 删除食材
        self.ingredient_repository.delete(cmd.ingredient_id).await?;

        // 4. 发布领域事件
        let event = IngredientEvent::IngredientDeleted {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
        };

        Ok(event)
    }
}