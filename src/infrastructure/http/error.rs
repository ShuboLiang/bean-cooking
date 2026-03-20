use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use utoipa::ToSchema;
use tracing::error;

use crate::domain::shared::errors::DomainError;

/// API 错误响应
#[derive(Debug, ToSchema)]
pub enum ApiError {
    /// 请求参数错误
    BadRequest(String),
    /// 未认证
    Unauthorized(String),
    /// 无权限
    Forbidden(String),
    /// 资源未找到
    NotFound(String),
    /// 资源冲突
    Conflict(String),
    /// 服务器内部错误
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
            DomainError::Database(msg) => {
                error!("数据库错误: {}", msg);
                ApiError::InternalError("服务器内部错误，请稍后重试".to_string())
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, 400, msg),
            ApiError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, 401, msg),
            ApiError::Forbidden(msg) => (StatusCode::FORBIDDEN, 403, msg),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, 404, msg),
            ApiError::Conflict(msg) => (StatusCode::CONFLICT, 409, msg),
            ApiError::InternalError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, 500, msg),
        };

        let body = Json(serde_json::json!({
            "code": code,
            "message": message,
        }));

        (status, body).into_response()
    }
}
