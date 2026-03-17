use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::application::ingredient::{
    CreateIngredientUseCase,
    UpdateIngredientUseCase,
    DeleteIngredientUseCase,
    ToggleIngredientVisibilityUseCase,
    CreateIngredientCommand,
    UpdateIngredientCommand,
    ToggleIngredientVisibilityCommand,
    DeleteIngredientCommand,
    NutritionInfoInput,
};
use crate::domain::ingredient::{
    entity::Ingredient,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::DomainError;
use crate::infrastructure::http::auth_middleware::AuthenticatedUserId;

/// API error types with HTTP status codes
#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    InternalError(String),
}

impl From<DomainError> for ApiError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::Validation(msg) => ApiError::BadRequest(msg),
            DomainError::NotFound(msg) => ApiError::NotFound(msg),
            DomainError::AlreadyExists(msg) => ApiError::Conflict(msg),
            DomainError::Forbidden(msg) => ApiError::Forbidden(msg),
            DomainError::Unauthorized => ApiError::Unauthorized("Unauthorized access".to_string()),
            DomainError::InvalidInput(msg) => ApiError::BadRequest(msg),
            DomainError::Database(msg) => ApiError::InternalError(format!("Database error: {}", msg)),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            ApiError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            ApiError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            ApiError::InternalError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(serde_json::json!({
            "error": message
        }));

        (status, body).into_response()
    }
}

/// Request DTO for creating an ingredient
#[derive(Debug, Deserialize)]
pub struct CreateIngredientRequest {
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoInput>,
}

/// Request DTO for updating an ingredient
#[derive(Debug, Deserialize)]
pub struct UpdateIngredientRequest {
    pub name: Option<String>,
    pub category: Option<String>,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoInput>,
}

/// Request DTO for toggling visibility
#[derive(Debug, Deserialize)]
pub struct ToggleVisibilityRequest {
    pub is_public: bool,
}

/// Ingredient API handler
pub struct IngredientHandler<R: IngredientRepository + Clone> {
    create_use_case: CreateIngredientUseCase<R>,
    update_use_case: UpdateIngredientUseCase<R>,
    delete_use_case: DeleteIngredientUseCase<R>,
    toggle_visibility_use_case: ToggleIngredientVisibilityUseCase<R>,
    pub repository: R,
}

impl<R: IngredientRepository + Clone> IngredientHandler<R> {
    pub fn new(repository: R) -> Self {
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
        }
    }

    /// POST /ingredients - Create a new ingredient
    pub async fn create_ingredient(
        AuthenticatedUserId(user_id_str): AuthenticatedUserId,
        State(handler): State<Arc<IngredientHandler<R>>>,
        Json(req): Json<CreateIngredientRequest>,
    ) -> Result<Json<Ingredient>, ApiError> {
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
        Ok(Json(ingredient))
    }

    /// PUT /ingredients/:id - Update an ingredient
    pub async fn update_ingredient(
        AuthenticatedUserId(user_id_str): AuthenticatedUserId,
        State(handler): State<Arc<IngredientHandler<R>>>,
        Path(id): Path<Uuid>,
        Json(req): Json<UpdateIngredientRequest>,
    ) -> Result<Json<Ingredient>, ApiError> {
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
        Ok(Json(ingredient))
    }

    /// DELETE /ingredients/:id - Delete an ingredient
    pub async fn delete_ingredient(
        AuthenticatedUserId(user_id_str): AuthenticatedUserId,
        State(handler): State<Arc<IngredientHandler<R>>>,
        Path(id): Path<Uuid>,
    ) -> Result<StatusCode, ApiError> {
        let user_id = Uuid::parse_str(&user_id_str)
            .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

        let cmd = DeleteIngredientCommand {
            ingredient_id: id,
            user_id,
        };

        handler.delete_use_case.execute(cmd).await?;
        Ok(StatusCode::NO_CONTENT)
    }

    /// PATCH /ingredients/:id/visibility - Toggle ingredient visibility
    pub async fn toggle_visibility(
        AuthenticatedUserId(user_id_str): AuthenticatedUserId,
        State(handler): State<Arc<IngredientHandler<R>>>,
        Path(id): Path<Uuid>,
        Json(req): Json<ToggleVisibilityRequest>,
    ) -> Result<Json<Ingredient>, ApiError> {
        let user_id = Uuid::parse_str(&user_id_str)
            .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

        let cmd = ToggleIngredientVisibilityCommand {
            ingredient_id: id,
            is_public: req.is_public,
            user_id,
        };

        let (ingredient, _event) = handler.toggle_visibility_use_case.execute(cmd).await?;
        Ok(Json(ingredient))
    }

    /// GET /ingredients/:id - Get ingredient by ID
    pub async fn get_ingredient(
        AuthenticatedUserId(user_id_str): AuthenticatedUserId,
        State(handler): State<Arc<IngredientHandler<R>>>,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Ingredient>, ApiError> {
        let user_id = Uuid::parse_str(&user_id_str)
            .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

        let ingredient = handler.repository.find_by_id(id).await?
            .ok_or_else(|| ApiError::NotFound("Ingredient not found".to_string()))?;

        // Check if user can view this ingredient
        if !ingredient.can_view(user_id) {
            return Err(ApiError::Forbidden("You don't have permission to view this ingredient".to_string()));
        }

        Ok(Json(ingredient))
    }

    /// GET /ingredients - List user's ingredients
    pub async fn list_ingredients(
        AuthenticatedUserId(user_id_str): AuthenticatedUserId,
        State(handler): State<Arc<IngredientHandler<R>>>,
    ) -> Result<Json<Vec<Ingredient>>, ApiError> {
        let user_id = Uuid::parse_str(&user_id_str)
            .map_err(|_| ApiError::BadRequest("Invalid user ID format".to_string()))?;

        let ingredients = handler.repository.find_visible_by_user(user_id).await?;
        Ok(Json(ingredients))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ingredient::value_objects::NutritionInfo;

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
