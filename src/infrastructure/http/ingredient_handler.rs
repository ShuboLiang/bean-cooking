use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::application::ingredient::{
    CreateIngredientCommand, CreateIngredientUseCase, DeleteIngredientCommand,
    DeleteIngredientUseCase, NutritionInfoInput, ToggleIngredientVisibilityCommand,
    ToggleIngredientVisibilityUseCase, UpdateIngredientCommand, UpdateIngredientUseCase,
};
use crate::domain::ingredient::{
    entity::{Ingredient, IngredientCategory},
    repository::IngredientRepository,
};
use crate::domain::shared::pagination::{PaginatedResponse, PaginationParams};
use crate::infrastructure::http::auth_middleware::AuthenticatedUserId;
use crate::infrastructure::http::error::ApiError;
use crate::infrastructure::http::response::ApiResponse;
use crate::infrastructure::persistence::{IngredientRepositoryImpl, PantryRepositoryImpl};

/// 食材响应 DTO
#[derive(Debug, Serialize, ToSchema)]
pub struct IngredientResponse {
    /// 食材ID
    pub id: Uuid,
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: IngredientCategory,
    /// 保质期（天）
    pub shelf_life_days: Option<u32>,
    /// 营养信息
    pub nutrition_info: Option<crate::domain::ingredient::value_objects::NutritionInfo>,
    /// 创建者ID
    pub created_by: Uuid,
    /// 是否公开
    pub is_public: bool,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl From<Ingredient> for IngredientResponse {
    fn from(ingredient: Ingredient) -> Self {
        Self {
            id: ingredient.id,
            name: ingredient.name,
            category: ingredient.category,
            shelf_life_days: ingredient.shelf_life_days,
            nutrition_info: ingredient.nutrition_info,
            created_by: ingredient.created_by,
            is_public: ingredient.is_public,
            created_at: ingredient.created_at,
        }
    }
}

/// 库存项响应 DTO
#[derive(Debug, Serialize, ToSchema)]
pub struct PantryItemResponse {
    /// 食材ID
    pub ingredient_id: Uuid,
    /// 数量
    pub amount: f32,
    /// 单位
    pub unit: String,
    /// 过期时间
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<crate::domain::user::value_objects::PantryItem> for PantryItemResponse {
    fn from(item: crate::domain::user::value_objects::PantryItem) -> Self {
        Self {
            ingredient_id: item.ingredient_id,
            amount: item.amount,
            unit: item.unit,
            expires_at: item.expires_at,
        }
    }
}

/// 创建食材请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateIngredientRequest {
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: IngredientCategory,
    /// 保质期（天）
    pub shelf_life_days: Option<u32>,
    /// 营养信息
    pub nutrition_info: Option<NutritionInfoInput>,
}

/// 更新食材请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateIngredientRequest {
    /// 食材名称
    pub name: Option<String>,
    /// 分类
    pub category: Option<IngredientCategory>,
    /// 保质期（天）
    pub shelf_life_days: Option<u32>,
    /// 营养信息
    pub nutrition_info: Option<NutritionInfoInput>,
}

/// 切换可见性请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct ToggleVisibilityRequest {
    /// 是否公开
    pub is_public: bool,
}

fn default_page() -> u64 {
    1
}

fn default_page_size() -> u64 {
    20
}

/// 搜索食材查询参数
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchIngredientsQuery {
    /// 搜索关键词
    pub name: String,
    /// 页码，从 1 开始
    pub page: Option<u64>,
    /// 每页条数
    pub page_size: Option<u64>,
}

/// 食材列表查询参数
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListIngredientsQuery {
    /// 页码，从 1 开始
    pub page: Option<u64>,
    /// 每页条数
    pub page_size: Option<u64>,
    /// 按分类筛选（可选）
    pub category: Option<String>,
}

/// 食材 API Handler
pub struct IngredientHandler<R: IngredientRepository + Clone> {
    create_use_case: CreateIngredientUseCase<R>,
    update_use_case: UpdateIngredientUseCase<R>,
    delete_use_case: DeleteIngredientUseCase<R>,
    toggle_visibility_use_case: ToggleIngredientVisibilityUseCase<R>,
    pub repository: R,
    pub pantry_repository: PantryRepositoryImpl,
}

impl<R: IngredientRepository + Clone> IngredientHandler<R> {
    pub fn new(repository: R, pantry_repository: PantryRepositoryImpl) -> Self {
        let create_use_case = CreateIngredientUseCase::new(repository.clone());
        let update_use_case = UpdateIngredientUseCase::new(repository.clone());
        let delete_use_case = DeleteIngredientUseCase::new(repository.clone());
        let toggle_visibility_use_case = ToggleIngredientVisibilityUseCase::new(repository.clone());

        Self {
            create_use_case,
            update_use_case,
            delete_use_case,
            toggle_visibility_use_case,
            repository,
            pantry_repository,
        }
    }
}

/// 创建新食材
#[utoipa::path(
    post,
    path = "/api/ingredients",
    request_body = CreateIngredientRequest,
    responses(
        (status = 200, description = "创建成功", body = ApiResponse<IngredientResponse>),
        (status = 400, description = "请求参数错误"),
        (status = 401, description = "未认证")
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "食材管理"
)]
pub async fn create_ingredient(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Json(req): Json<CreateIngredientRequest>,
) -> Result<ApiResponse<IngredientResponse>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let cmd = CreateIngredientCommand {
        name: req.name,
        category: req.category,
        shelf_life_days: req.shelf_life_days,
        nutrition_info: req.nutrition_info,
        user_id,
    };

    let (ingredient, _event) = handler.create_use_case.execute(cmd).await?;
    Ok(ApiResponse::ok(ingredient.into()))
}

/// 更新食材
#[utoipa::path(
    put,
    path = "/api/ingredients/{id}",
    params(
        ("id" = Uuid, Path, description = "食材ID")
    ),
    request_body = UpdateIngredientRequest,
    responses(
        (status = 200, description = "更新成功", body = ApiResponse<IngredientResponse>),
        (status = 400, description = "请求参数错误"),
        (status = 401, description = "未认证"),
        (status = 404, description = "食材不存在")
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "食材管理"
)]
pub async fn update_ingredient(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateIngredientRequest>,
) -> Result<ApiResponse<IngredientResponse>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let cmd = UpdateIngredientCommand {
        ingredient_id: id,
        name: req.name,
        category: req.category,
        shelf_life_days: req.shelf_life_days,
        nutrition_info: req.nutrition_info,
        user_id,
    };

    let (ingredient, _event) = handler.update_use_case.execute(cmd).await?;
    Ok(ApiResponse::ok(ingredient.into()))
}

/// 删除食材
#[utoipa::path(
    delete,
    path = "/api/ingredients/{id}",
    params(
        ("id" = Uuid, Path, description = "食材ID")
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 401, description = "未认证"),
        (status = 404, description = "食材不存在")
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "食材管理"
)]
pub async fn delete_ingredient(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let cmd = DeleteIngredientCommand {
        ingredient_id: id,
        user_id,
    };

    handler.delete_use_case.execute(cmd).await?;
    Ok(ApiResponse::with_message((), "删除成功"))
}

/// 切换食材可见性
#[utoipa::path(
    patch,
    path = "/api/ingredients/{id}/visibility",
    params(
        ("id" = Uuid, Path, description = "食材ID")
    ),
    request_body = ToggleVisibilityRequest,
    responses(
        (status = 200, description = "切换成功", body = ApiResponse<IngredientResponse>),
        (status = 401, description = "未认证"),
        (status = 404, description = "食材不存在")
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "食材管理"
)]
pub async fn toggle_visibility(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Path(id): Path<Uuid>,
    Json(req): Json<ToggleVisibilityRequest>,
) -> Result<ApiResponse<IngredientResponse>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let cmd = ToggleIngredientVisibilityCommand {
        ingredient_id: id,
        is_public: req.is_public,
        user_id,
    };

    let (ingredient, _event) = handler.toggle_visibility_use_case.execute(cmd).await?;
    Ok(ApiResponse::ok(ingredient.into()))
}

/// 获取单个食材
#[utoipa::path(
    get,
    path = "/api/ingredients/{id}",
    params(
        ("id" = Uuid, Path, description = "食材ID")
    ),
    responses(
        (status = 200, description = "获取成功", body = ApiResponse<IngredientResponse>),
        (status = 401, description = "未认证"),
        (status = 403, description = "无权限"),
        (status = 404, description = "食材不存在")
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "食材管理"
)]
pub async fn get_ingredient(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<IngredientResponse>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let ingredient = handler
        .repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("Ingredient not found".to_string()))?;

    // 检查用户是否可以查看该食材
    if !ingredient.can_view(user_id) {
        return Err(ApiError::Forbidden(
            "You don't have permission to view this ingredient".to_string(),
        ));
    }

    Ok(ApiResponse::ok(ingredient.into()))
}

/// 获取食材列表
#[utoipa::path(
    get,
    path = "/api/ingredients",
    params(
        ListIngredientsQuery
    ),
    responses(
        (status = 200, description = "获取成功", body = ApiResponse<PaginatedResponse<IngredientResponse>>),
        (status = 401, description = "未认证")
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "食材管理"
)]
pub async fn list_ingredients(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Query(query): Query<ListIngredientsQuery>,
) -> Result<ApiResponse<PaginatedResponse<IngredientResponse>>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let pagination = PaginationParams {
        page: query.page.unwrap_or(1),
        page_size: query.page_size.unwrap_or(20),
    }
    .normalized();

    let (ingredients, total) = if let Some(category) = &query.category {
        handler
            .repository
            .find_by_category(category, &pagination)
            .await?
    } else {
        handler
            .repository
            .find_visible_by_user(user_id, &pagination)
            .await?
    };

    Ok(ApiResponse::ok(PaginatedResponse::new(
        ingredients.into_iter().map(Into::into).collect(),
        total,
        &pagination,
    )))
}

/// 获取当前用户创建的食材列表
#[utoipa::path(
    get,
    path = "/api/ingredients/mine",
    params(PaginationParams),
    responses(
        (status = 200, description = "获取成功", body = ApiResponse<PaginatedResponse<IngredientResponse>>),
        (status = 401, description = "未认证")
    ),
    security(("bearer_auth" = [])),
    tag = "食材管理"
)]
pub async fn list_my_ingredients(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Query(pagination): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResponse<IngredientResponse>>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let pagination = pagination.normalized();
    let (ingredients, total) = handler
        .repository
        .find_by_creator(user_id, &pagination)
        .await?;

    Ok(ApiResponse::ok(PaginatedResponse::new(
        ingredients.into_iter().map(Into::into).collect(),
        total,
        &pagination,
    )))
}

/// 获取公开食材列表
#[utoipa::path(
    get,
    path = "/api/ingredients/public",
    params(PaginationParams),
    responses(
        (status = 200, description = "获取成功", body = ApiResponse<PaginatedResponse<IngredientResponse>>),
        (status = 401, description = "未认证")
    ),
    security(("bearer_auth" = [])),
    tag = "食材管理"
)]
pub async fn list_public_ingredients(
    AuthenticatedUserId(_user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Query(pagination): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResponse<IngredientResponse>>, ApiError> {
    let pagination = pagination.normalized();
    let (ingredients, total) = handler.repository.find_public(&pagination).await?;

    Ok(ApiResponse::ok(PaginatedResponse::new(
        ingredients.into_iter().map(Into::into).collect(),
        total,
        &pagination,
    )))
}

/// 搜索食材
#[utoipa::path(
    get,
    path = "/api/ingredients/search",
    params(SearchIngredientsQuery),
    responses(
        (status = 200, description = "获取成功", body = ApiResponse<PaginatedResponse<IngredientResponse>>),
        (status = 401, description = "未认证")
    ),
    security(("bearer_auth" = [])),
    tag = "食材管理"
)]
pub async fn search_ingredients(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Query(query): Query<SearchIngredientsQuery>,
) -> Result<ApiResponse<PaginatedResponse<IngredientResponse>>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let pagination = PaginationParams {
        page: query.page.unwrap_or(1),
        page_size: query.page_size.unwrap_or(20),
    }
    .normalized();

    let (ingredients, total) = handler
        .repository
        .search_by_name(&query.name, user_id, &pagination)
        .await?;

    Ok(ApiResponse::ok(PaginatedResponse::new(
        ingredients.into_iter().map(Into::into).collect(),
        total,
        &pagination,
    )))
}

/// 快速创建食材并添加到库存请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct QuickCreateAndAddToPantryRequest {
    /// 食材名称
    pub ingredient_name: String,
    /// 分类
    pub category: IngredientCategory,
    /// 数量
    pub amount: f32,
    /// 单位
    pub unit: String,
}

/// 快速创建食材并添加到库存响应
#[derive(Debug, Serialize, ToSchema)]
pub struct QuickCreateAndAddToPantryResponse {
    /// 食材信息
    pub ingredient: IngredientResponse,
    /// 库存项信息
    pub pantry_item: PantryItemResponse,
}

/// 快速创建食材并添加到库存
#[utoipa::path(
    post,
    path = "/api/ingredients/quick-add",
    request_body = QuickCreateAndAddToPantryRequest,
    responses(
        (status = 200, description = "创建成功", body = ApiResponse<QuickCreateAndAddToPantryResponse>),
        (status = 400, description = "请求参数错误"),
        (status = 401, description = "未认证")
    ),
    security(("bearer_auth" = [])),
    tag = "食材管理"
)]
pub async fn quick_create_add_pantry(
    AuthenticatedUserId(user_id_str): AuthenticatedUserId,
    State(handler): State<Arc<IngredientHandler<IngredientRepositoryImpl>>>,
    Json(req): Json<QuickCreateAndAddToPantryRequest>,
) -> Result<ApiResponse<QuickCreateAndAddToPantryResponse>, ApiError> {
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

    let cmd = crate::application::ingredient::QuickCreateAndAddToPantryCommand {
        ingredient_name: req.ingredient_name,
        category: req.category,
        amount: req.amount,
        unit: req.unit,
        user_id,
    };

    let use_case = crate::application::ingredient::QuickCreateAndAddToPantryUseCase::new(
        handler.repository.clone(),
        handler.pantry_repository.clone(),
    );
    let (ingredient, pantry_item, _event) = use_case.execute(cmd).await?;

    Ok(ApiResponse::ok(QuickCreateAndAddToPantryResponse {
        ingredient: ingredient.into(),
        pantry_item: pantry_item.into(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ingredient::value_objects::NutritionInfo;
    use crate::domain::shared::errors::DomainError;

    #[test]
    fn test_nutrition_info_input_conversion() {
        let input = NutritionInfoInput {
            calories_per_100g: Some(100.0),
            protein: Some(20.0),
            fat: Some(10.0),
            carbohydrates: Some(30.0),
        };

        let nutrition_info: NutritionInfo = input.into();

        assert_eq!(nutrition_info.calories_per_100g, 100.0);
        assert_eq!(nutrition_info.protein, 20.0);
        assert_eq!(nutrition_info.fat, 10.0);
        assert_eq!(nutrition_info.carbohydrates, 30.0);
    }

    #[test]
    fn test_nutrition_info_input_default_values() {
        let input = NutritionInfoInput {
            calories_per_100g: None,
            protein: None,
            fat: None,
            carbohydrates: None,
        };

        let nutrition_info: NutritionInfo = input.into();

        assert_eq!(nutrition_info.calories_per_100g, 0.0);
        assert_eq!(nutrition_info.protein, 0.0);
        assert_eq!(nutrition_info.fat, 0.0);
        assert_eq!(nutrition_info.carbohydrates, 0.0);
    }

    #[test]
    fn test_api_error_from_domain_error() {
        let domain_error = DomainError::NotFound("test".to_string());
        let api_error: ApiError = domain_error.into();

        match api_error {
            ApiError::NotFound(msg) => assert_eq!(msg, "test"),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[test]
    fn test_api_error_from_validation_error() {
        let domain_error = DomainError::Validation("invalid input".to_string());
        let api_error: ApiError = domain_error.into();

        match api_error {
            ApiError::BadRequest(msg) => assert_eq!(msg, "invalid input"),
            _ => panic!("Expected BadRequest error"),
        }
    }

    #[test]
    fn test_api_error_from_forbidden_error() {
        let domain_error = DomainError::Forbidden("access denied".to_string());
        let api_error: ApiError = domain_error.into();

        match api_error {
            ApiError::Forbidden(msg) => assert_eq!(msg, "access denied"),
            _ => panic!("Expected Forbidden error"),
        }
    }

    #[test]
    fn test_api_error_from_already_exists_error() {
        let domain_error = DomainError::AlreadyExists("duplicate".to_string());
        let api_error: ApiError = domain_error.into();

        match api_error {
            ApiError::Conflict(msg) => assert_eq!(msg, "duplicate"),
            _ => panic!("Expected Conflict error"),
        }
    }
}
