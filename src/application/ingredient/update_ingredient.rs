use crate::application::ingredient::commands::UpdateIngredientCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct UpdateIngredientUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> UpdateIngredientUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: UpdateIngredientCommand,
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

        // 3. 更新字段
        if let Some(name) = cmd.name {
            // 如果修改名称,检查新名称是否已存在
            if name != ingredient.name {
                let name_exists = self.ingredient_repository
                    .exists_by_name_and_creator(&name, cmd.user_id)
                    .await?;

                if name_exists {
                    return Err(DomainError::AlreadyExists(
                        format!("食材 '{}' 已存在", name)
                    ));
                }
                ingredient.name = name;
            }
        }

        if let Some(category) = cmd.category {
            ingredient.category = category;
        }

        if let Some(shelf_life_days) = cmd.shelf_life_days {
            ingredient.shelf_life_days = Some(shelf_life_days);
        }

        if let Some(nutrition_info) = cmd.nutrition_info {
            ingredient.nutrition_info = Some(nutrition_info.into());
        }

        // 4. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 5. 发布领域事件
        let event = IngredientEvent::IngredientUpdated {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
        };

        Ok((ingredient, event))
    }
}