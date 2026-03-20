use axum::{extract::State, Json};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;

use crate::application::user::{
    RegisterUserUseCase,
    LoginUserUseCase,
    RegisterUserCommand,
    LoginUserCommand,
};
use crate::domain::user::services::{PasswordHasher, TokenGenerator};
use crate::domain::user::repository::UserRepository;
use crate::infrastructure::http::error::ApiError;
use crate::infrastructure::http::response::ApiResponse;
use crate::infrastructure::persistence::UserRepositoryImpl;

/// 注册用户请求
#[derive(Debug, serde::Deserialize, ToSchema)]
pub struct RegisterUserRequest {
    /// 邮箱地址
    pub email: String,
    /// 用户名（3-20个字符）
    pub username: String,
    /// 密码（至少6个字符）
    pub password: String,
}

/// 登录用户请求
#[derive(Debug, serde::Deserialize, ToSchema)]
pub struct LoginUserRequest {
    /// 邮箱地址
    pub email: String,
    /// 密码
    pub password: String,
}

/// 用户响应（不包含敏感信息）
#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    /// 用户ID
    pub id: uuid::Uuid,
    /// 邮箱地址
    pub email: String,
    /// 用户名
    pub username: String,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 注册用户响应
#[derive(Debug, Serialize, ToSchema)]
pub struct RegisterUserResponse {
    /// 用户信息
    pub user: UserResponse,
}

/// 登录用户响应
#[derive(Debug, Serialize, ToSchema)]
pub struct LoginUserResponse {
    /// JWT token
    pub token: String,
    /// 用户信息
    pub user: UserResponse,
}

impl From<crate::domain::user::entity::User> for UserResponse {
    fn from(user: crate::domain::user::entity::User) -> Self {
        Self {
            id: user.id,
            email: user.email.value().to_string(),
            username: user.username,
            created_at: user.created_at,
        }
    }
}

/// 用户 API Handler
pub struct UserHandler<R: UserRepository + Clone, H: PasswordHasher + Clone, T: TokenGenerator + Clone> {
    register_use_case: RegisterUserUseCase<R, H>,
    login_use_case: LoginUserUseCase<R, H, T>,
}

impl<R: UserRepository + Clone, H: PasswordHasher + Clone, T: TokenGenerator + Clone> UserHandler<R, H, T> {
    pub fn new(user_repo: R, password_hasher: H, token_generator: T) -> Self {
        let register_use_case = RegisterUserUseCase::new(user_repo.clone(), password_hasher.clone());
        let login_use_case = LoginUserUseCase::new(user_repo, password_hasher, token_generator);

        Self {
            register_use_case,
            login_use_case,
        }
    }
}

/// 用户注册
#[utoipa::path(
    post,
    path = "/api/auth/register",
    request_body = RegisterUserRequest,
    responses(
        (status = 200, description = "注册成功", body = ApiResponse<RegisterUserResponse>),
        (status = 400, description = "请求参数错误"),
        (status = 409, description = "邮箱或用户名已被使用")
    ),
    tag = "用户认证"
)]
pub async fn register_user(
    State(handler): State<Arc<UserHandler<UserRepositoryImpl, crate::infrastructure::crypto::BcryptJwtAdapter, crate::infrastructure::crypto::BcryptJwtAdapter>>>,
    Json(req): Json<RegisterUserRequest>,
) -> Result<ApiResponse<RegisterUserResponse>, ApiError> {
    let cmd = RegisterUserCommand {
        email: req.email,
        username: req.username,
        password: req.password,
    };

    let (user, _event) = handler.register_use_case.execute(cmd).await?;

    Ok(ApiResponse::ok(RegisterUserResponse {
        user: user.into(),
    }))
}

/// 用户登录
#[utoipa::path(
    post,
    path = "/api/auth/login",
    request_body = LoginUserRequest,
    responses(
        (status = 200, description = "登录成功", body = ApiResponse<LoginUserResponse>),
        (status = 400, description = "请求参数错误"),
        (status = 401, description = "邮箱或密码错误")
    ),
    tag = "用户认证"
)]
pub async fn login_user(
    State(handler): State<Arc<UserHandler<UserRepositoryImpl, crate::infrastructure::crypto::BcryptJwtAdapter, crate::infrastructure::crypto::BcryptJwtAdapter>>>,
    Json(req): Json<LoginUserRequest>,
) -> Result<ApiResponse<LoginUserResponse>, ApiError> {
    let cmd = LoginUserCommand {
        email: req.email,
        password: req.password,
    };

    let (user, token) = handler.login_use_case.execute(cmd).await?;

    Ok(ApiResponse::ok(LoginUserResponse {
        token,
        user: user.into(),
    }))
}
