use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

/// 通用 API 成功响应
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse<T: Serialize> {
    /// 状态码（与 HTTP 状态码一致）
    pub code: u16,
    /// 响应消息
    pub message: String,
    /// 响应数据
    pub data: T,
}

impl<T: Serialize + Send + Sync + 'static> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

impl<T: Serialize> ApiResponse<T> {
    /// 创建成功响应
    pub fn ok(data: T) -> Self {
        Self {
            code: 200,
            message: "success".to_string(),
            data,
        }
    }

    /// 创建带自定义消息的成功响应
    pub fn with_message(data: T, message: impl Into<String>) -> Self {
        Self {
            code: 200,
            message: message.into(),
            data,
        }
    }
}

/// 通用 API 错误响应
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    /// 错误码
    pub code: u16,
    /// 错误消息
    pub message: String,
}
