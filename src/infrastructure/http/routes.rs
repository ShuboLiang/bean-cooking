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
    IngredientRepositoryImpl, RecipeRepositoryImpl, UserRepositoryImpl, PantryRepositoryImpl,
};
use crate::infrastructure::http::{
    ingredient_handler::{
        IngredientHandler,
        create_ingredient,
        update_ingredient,
        delete_ingredient,
        toggle_visibility,
        get_ingredient,
        list_ingredients,
        list_my_ingredients,
        list_public_ingredients,
        search_ingredients,
        quick_create_add_pantry,
    },
    user_handler::{
        UserHandler,
        register_user,
        login_user,
        RegisterUserRequest,
        LoginUserRequest,
        RegisterUserResponse,
        LoginUserResponse,
        UserResponse,
    },
    auth_middleware::{AuthState, jwt_auth_middleware},
};
use crate::infrastructure::config::JwtConfig;
use crate::infrastructure::crypto::BcryptJwtAdapter;
use crate::infrastructure::http::ingredient_handler::{
    CreateIngredientRequest, UpdateIngredientRequest, ToggleVisibilityRequest,
    IngredientResponse, PantryItemResponse,
    QuickCreateAndAddToPantryResponse,
};
use crate::domain::shared::pagination::PaginatedResponse;
use crate::infrastructure::http::error::ApiError;
use crate::infrastructure::http::response::{ApiResponse, ErrorResponse};
use crate::domain::shared::pagination::PaginationParams;

/// JWT Bearer 认证安全配置
struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
        }
    }
}

/// OpenAPI 文档配置
#[derive(OpenApi)]
#[openapi(
    paths(
        crate::infrastructure::http::ingredient_handler::create_ingredient,
        crate::infrastructure::http::ingredient_handler::update_ingredient,
        crate::infrastructure::http::ingredient_handler::delete_ingredient,
        crate::infrastructure::http::ingredient_handler::toggle_visibility,
        crate::infrastructure::http::ingredient_handler::get_ingredient,
        crate::infrastructure::http::ingredient_handler::list_ingredients,
        crate::infrastructure::http::ingredient_handler::list_my_ingredients,
        crate::infrastructure::http::ingredient_handler::list_public_ingredients,
        crate::infrastructure::http::ingredient_handler::search_ingredients,
        crate::infrastructure::http::ingredient_handler::quick_create_add_pantry,
        crate::infrastructure::http::user_handler::register_user,
        crate::infrastructure::http::user_handler::login_user,
    ),
    components(
        schemas(
            IngredientResponse,
            PantryItemResponse,
            CreateIngredientRequest,
            UpdateIngredientRequest,
            ToggleVisibilityRequest,
            ApiError,
            PaginationParams,
            crate::domain::shared::pagination::PaginatedResponse<IngredientResponse>,
            RegisterUserRequest,
            LoginUserRequest,
            RegisterUserResponse,
            LoginUserResponse,
            UserResponse,
            crate::infrastructure::http::ingredient_handler::QuickCreateAndAddToPantryRequest,
            crate::infrastructure::http::ingredient_handler::QuickCreateAndAddToPantryResponse,
            ApiResponse<IngredientResponse>,
            ApiResponse<UserResponse>,
            ApiResponse<RegisterUserResponse>,
            ApiResponse<LoginUserResponse>,
            ApiResponse<PaginatedResponse<IngredientResponse>>,
            ApiResponse<QuickCreateAndAddToPantryResponse>,
            ErrorResponse,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "食材管理", description = "食材相关 API"),
        (name = "用户认证", description = "用户注册和登录 API")
    )
)]
struct ApiDoc;

/// 用户 Handler 类型别名
pub type UserHandlerType = UserHandler<UserRepositoryImpl, BcryptJwtAdapter, BcryptJwtAdapter>;

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub ingredient_repo: Arc<IngredientRepositoryImpl>,
    pub user_repo: Arc<UserRepositoryImpl>,
    pub recipe_repo: Arc<RecipeRepositoryImpl>,
    pub ingredient_handler: Arc<IngredientHandler<IngredientRepositoryImpl>>,
    pub user_handler: Arc<UserHandlerType>,
    pub auth_state: AuthState,
}

impl AppState {
    pub fn new(db: DatabaseConnection, jwt_config: JwtConfig) -> Self {
        let ingredient_repo = Arc::new(IngredientRepositoryImpl::new(db.clone()));
        let pantry_repo = PantryRepositoryImpl::new(db.clone());
        let ingredient_handler = Arc::new(IngredientHandler::new((*ingredient_repo).clone(), pantry_repo));

        let user_repo = Arc::new(UserRepositoryImpl::new(db.clone()));
        let bcrypt_jwt = BcryptJwtAdapter::new(jwt_config.secret.clone());
        let user_handler = Arc::new(UserHandler::new(
            (*user_repo).clone(),
            bcrypt_jwt.clone(),
            bcrypt_jwt,
        ));

        Self {
            ingredient_repo,
            user_repo,
            recipe_repo: Arc::new(RecipeRepositoryImpl::new(db.clone())),
            ingredient_handler,
            user_handler,
            auth_state: AuthState::new(jwt_config),
            db,
        }
    }
}

/// 创建所有路由
pub fn create_routes(state: AppState) -> Router {
    let ingredient_handler = state.ingredient_handler.clone();
    let user_handler = state.user_handler.clone();
    let auth_state = state.auth_state.clone();

    // 公开路由
    let public_routes = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/auth/register", post(register_user))
        .route("/api/auth/login", post(login_user))
        .with_state(user_handler);

    // 需要认证的路由
    let protected_routes = Router::new()
        .route("/api/ingredients", post(create_ingredient))
        .route("/api/ingredients", get(list_ingredients))
        .route("/api/ingredients/mine", get(list_my_ingredients))
        .route("/api/ingredients/public", get(list_public_ingredients))
        .route("/api/ingredients/search", get(search_ingredients))
        .route("/api/ingredients/quick-add", post(quick_create_add_pantry))
        .route("/api/ingredients/:id", get(get_ingredient))
        .route("/api/ingredients/:id", put(update_ingredient))
        .route("/api/ingredients/:id", delete(delete_ingredient))
        .route("/api/ingredients/:id/visibility", patch(toggle_visibility))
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
            .url("/api-docs/openapi.json", ApiDoc::openapi())
            .config(utoipa_swagger_ui::Config::new(["/api-docs/openapi.json"])
                .persist_authorization(true)))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

// Recipe Handler 函数（临时实现）
async fn create_recipe_handler() -> &'static str {
    "Create recipe - TODO"
}

async fn list_recipes_handler() -> &'static str {
    "List recipes - TODO"
}

async fn get_recipe_handler() -> &'static str {
    "Get recipe - TODO"
}
