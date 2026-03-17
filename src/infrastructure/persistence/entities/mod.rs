//! SeaORM 数据库实体模型
//!
//! 这个模块包含所有数据库表的 SeaORM entity 定义。

pub mod users;
pub mod ingredients;
pub mod user_pantries;
pub mod recipes;
pub mod recipe_ingredients;
pub mod recipe_steps;
pub mod user_favorites;
pub mod recommendation_history;

// 重新导出所有 entities，方便使用
pub use users::Entity as Users;
pub use ingredients::Entity as Ingredients;
pub use user_pantries::Entity as UserPantries;
pub use recipes::Entity as Recipes;
pub use recipe_ingredients::Entity as RecipeIngredients;
pub use recipe_steps::Entity as RecipeSteps;
pub use user_favorites::Entity as UserFavorites;
pub use recommendation_history::Entity as RecommendationHistory;
