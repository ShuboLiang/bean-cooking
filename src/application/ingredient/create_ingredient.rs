use crate::application::ingredient::commands::CreateIngredientCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct CreateIngredientUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> CreateIngredientUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: CreateIngredientCommand,
    ) -> Result<(Ingredient, IngredientEvent)> {
        // 1. 检查同用户是否已存在同名食材
        let name_exists = self.ingredient_repository
            .exists_by_name_and_creator(&cmd.name, cmd.user_id)
            .await?;

        if name_exists {
            return Err(DomainError::AlreadyExists(
                format!("食材 '{}' 已存在", cmd.name)
            ));
        }

        // 2. 创建食材实体
        let ingredient = Ingredient::new(
            cmd.name,
            cmd.category,
            cmd.shelf_life_days,
            cmd.nutrition_info.map(|n| n.into()),
            cmd.user_id,
        )?;

        // 3. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 4. 发布领域事件
        let event = IngredientEvent::IngredientCreated {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
            name: ingredient.name.clone(),
        };

        Ok((ingredient, event))
    }
}