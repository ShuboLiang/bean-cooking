use axum::{
    routing::{get, post, put, patch, delete},
    Router,
};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::infrastructure::persistence::{
    IngredientRepositoryImpl, RecipeRepositoryImpl, UserRepositoryImpl,
};
use crate::infrastructure::http::{
    ingredient_handler::IngredientHandler,
    auth_middleware::{AuthState, jwt_auth_middleware},
};
use crate::infrastructure::config::JwtConfig;
use crate::domain::ingredient::entity::Ingredient;

/// OpenAPI 文档配置
#[derive(OpenApi)]
#[openapi(
    components(
        schemas(
            Ingredient,
            crate::infrastructure::http::ingredient_handler::CreateIngredientRequest,
            crate::infrastructure::http::ingredient_handler::UpdateIngredientRequest,
            crate::infrastructure::http::ingredient_handler::ToggleVisibilityRequest,
            crate::infrastructure::http::ingredient_handler::ApiError,
        )
    ),
    tags(
        (name = "食材管理", description = "食材相关 API")
    )
)]
)]
struct ApiDoc;

/// 应用状态，#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub ingredient_repo: Arc<IngredientRepositoryImpl>,
    pub user_repo: Arc<UserRepositoryImpl>,
    pub recipe_repo: Arc<RecipeRepositoryImpl>,
    pub ingredient_handler: Arc<IngredientHandler<IngredientRepositoryImpl>>,
    pub auth_state: AuthState,
}

impl AppState {
    pub fn new(db: DatabaseConnection, jwt_config: JwtConfig) -> Self {
        let ingredient_repo = Arc::new(IngredientRepositoryImpl::new(db.clone()));
        let ingredient_handler = Arc::new(IngredientHandler::new((*ingredient_repo).clone()));

        Self {
            ingredient_repo,
            user_repo: Arc::new(UserRepositoryImpl::new(db.clone())),
            recipe_repo: Arc::new(RecipeRepositoryImpl::new(db.clone())),
            ingredient_handler,
            auth_state: AuthState::new(jwt_config),
            db,
        }
    }
}

/// 创建所有路由
pub fn create_routes(state: AppState) -> Router {
    let ingredient_handler = state.ingredient_handler.clone();
    let auth_state = state.auth_state.clone();

    // 公开路由
    let public_routes = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/auth/register", post(register_user))
        .route("/api/auth/login", post(login_user));

    // 需要认证的路由
    let protected_routes = Router::new()
        .route("/api/ingredients", post(IngredientHandler::create_ingredient))
        .route("/api/ingredients", get(IngredientHandler::list_ingredients))
        .route("/api/ingredients/:id", get(IngredientHandler::get_ingredient))
        .route("/api/ingredients/:id", put(IngredientHandler::update_ingredient))
        .route("/api/ingredients/:id", delete(IngredientHandler::delete_ingredient))
        .route("/api/ingredients/:id/visibility", patch(IngredientHandler::toggle_visibility))
        .route("/api/recipes", post(create_recipe_handler))
        .route("/api/recipes", get(list_recipes_handler))
        .route("/api/recipes/:id", get(get_recipe_handler))
        .with_state(ingredient_handler)
        .route_layer(axum::middleware::from_fn_with_state(
            auth_state,
            jwt_auth_middleware,
        ));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .merge(SwaggerUi::new("/swagger")
            .url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

// Handler 函数（临时实现）
async fn register_user() -> &'static str {
    "Register user - TODO"
}

async fn login_user() -> &'static str {
    "Login user - TODO"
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
