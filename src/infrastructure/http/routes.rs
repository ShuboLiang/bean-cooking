use axum::{
    routing::{get, post},
    Router,
};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::infrastructure::persistence::{
    IngredientRepositoryImpl, RecipeRepositoryImpl, UserRepositoryImpl,
};

/// 应用状态，包含所有 Repository 实例
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub ingredient_repo: Arc<IngredientRepositoryImpl>,
    pub user_repo: Arc<UserRepositoryImpl>,
    pub recipe_repo: Arc<RecipeRepositoryImpl>,
}

impl AppState {
    pub fn new(db: DatabaseConnection) -> Self {
        Self {
            ingredient_repo: Arc::new(IngredientRepositoryImpl::new(db.clone())),
            user_repo: Arc::new(UserRepositoryImpl::new(db.clone())),
            recipe_repo: Arc::new(RecipeRepositoryImpl::new(db.clone())),
            db,
        }
    }
}

/// 创建所有路由
pub fn create_routes(state: AppState) -> Router {
    Router::new()
        // 健康检查
        .route("/health", get(health_check))
        // 用户认证
        .route("/api/auth/register", post(register_user))
        .route("/api/auth/login", post(login_user))
        // 食材管理
        .route("/api/ingredients", post(create_ingredient_handler))
        .route("/api/ingredients", get(list_ingredients_handler))
        .route("/api/ingredients/:id", get(get_ingredient_handler))
        .route("/api/ingredients/:id", post(update_ingredient_handler))
        .route("/api/ingredients/:id/delete", post(delete_ingredient_handler))
        // 菜谱管理
        .route("/api/recipes", post(create_recipe_handler))
        .route("/api/recipes", get(list_recipes_handler))
        .route("/api/recipes/:id", get(get_recipe_handler))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

// Handler 函数（临时实现）

async fn health_check() -> &'static str {
    "OK"
}

async fn register_user() -> &'static str {
    "Register endpoint - TODO"
}

async fn login_user() -> &'static str {
    "Login endpoint - TODO"
}

async fn create_ingredient_handler() -> &'static str {
    "Create ingredient - TODO"
}

async fn list_ingredients_handler() -> &'static str {
    "List ingredients - TODO"
}

async fn get_ingredient_handler() -> &'static str {
    "Get ingredient - TODO"
}

async fn update_ingredient_handler() -> &'static str {
    "Update ingredient - TODO"
}

async fn delete_ingredient_handler() -> &'static str {
    "Delete ingredient - TODO"
}

async fn create_recipe_handler() -> &'static str {
    "Create recipe - TODO"
}

async fn list_recipes_handler() -> &'static str {
    "List recipes - TODO"
}

async fn get_recipe_handler() -> &'static str {
    "Get recipe - TODO"
}
