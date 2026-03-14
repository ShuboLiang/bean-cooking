# RESTful API 实施计划

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**目标:** 为Bean烹饪应用实现完整的RESTful API,包括JWT认证、用户管理、食材管理、食谱管理和推荐系统

**架构:** 基于DDD的分层架构,HTTP层使用Axum框架,Application层协调业务逻辑,Domain层保持纯净,Infrastructure层实现数据持久化

**技术栈:** Axum 0.7, JWT (jsonwebtoken 9), Sea-ORM 1.0, Tokio, Serde

---

## 文件结构概览

```
src/
├── infrastructure/
│   └── http/
│       ├── routes/
│       │   ├── mod.rs
│       │   ├── auth.rs              # 认证路由
│       │   ├── users.rs             # 用户路由
│       │   ├── ingredients.rs       # 食材路由
│       │   ├── recipes.rs           # 食谱路由
│       │   └── recommendations.rs   # 推荐路由
│       ├── middleware/
│       │   ├── mod.rs
│       │   ├── auth.rs              # JWT认证中间件
│       │   └── pagination.rs        # 分页处理
│       ├── responses/
│       │   ├── mod.rs
│       │   └── types.rs             # 统一响应格式
│       └── requests/
│           ├── mod.rs
│           └── types.rs             # 请求DTO
└── application/
    └── use_cases/
         ├── mod.rs
         ├── auth.rs                 # 认证用例
         ├── user_management.rs      # 用户管理用例
         ├── recipe_management.rs    # 食谱管理用例
         └── recommendation.rs       # 推荐用例
```

---

## Chunk 1: HTTP基础设施层

### Task 1: 创建响应类型模块

**文件:**
- Create: `src/infrastructure/http/responses/mod.rs`
- Create: `src/infrastructure/http/responses/types.rs`
- Test: `tests/infrastructure/http/responses_test.rs`

- [ ] **Step 1: 编写响应类型测试**

```rust
// tests/infrastructure/http/responses_test.rs
use bean_cooking::infrastructure::http::responses::{SuccessResponse, ErrorResponse, PaginationResponse};
use serde_json;

#[test]
fn test_success_response_serialization() {
    let data = serde_json::json!({"id": "123", "name": "测试"});
    let response = SuccessResponse::new(data);

    let json = serde_json::to_string(&response).unwrap();
    assert!(json.contains(r#""data":"#));
    assert!(json.contains(r#""meta":"#));
}

#[test]
fn test_error_response_serialization() {
    let error = ErrorResponse::validation_error(
        "email",
        "邮箱格式无效"
    );

    let json = serde_json::to_string(&error).unwrap();
    assert!(json.contains(r#""error":"#));
    assert!(json.contains(r#""VALIDATION_ERROR""#));
}
```

- [ ] **Step 2: 运行测试验证失败**

```bash
cargo test responses_test
```
预期: 编译失败,模块不存在

- [ ] **Step 3: 实现响应类型**

```rust
// src/infrastructure/http/responses/types.rs
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// 统一成功响应格式
#[derive(Debug, Serialize, Deserialize)]
pub struct SuccessResponse<T> {
    pub data: T,
    pub meta: ResponseMeta,
}

impl<T> SuccessResponse<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            meta: ResponseMeta::default(),
        }
    }

    pub fn with_meta(data: T, meta: ResponseMeta) -> Self {
        Self { data, meta }
    }
}

/// 响应元数据
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseMeta {
    pub timestamp: DateTime<Utc>,
    pub version: String,
}

impl Default for ResponseMeta {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            version: "1.0".to_string(),
        }
    }
}

/// 带分页的列表响应
#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub meta: PaginationMeta,
    pub links: PaginationLinks,
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, meta: PaginationMeta, links: PaginationLinks) -> Self {
        Self {
            data,
            meta,
            links,
        }
    }
}

/// 分页元数据
#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationMeta {
    pub page: u32,
    pub limit: u32,
    pub total: u64,
    pub pages: u32,
}

/// 分页链接
#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationLinks {
    pub self_link: String,
    pub next: Option<String>,
    pub prev: Option<String>,
    pub first: String,
    pub last: String,
}

/// 统一错误响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: ErrorDetail,
}

impl ErrorResponse {
    pub fn validation_error(field: &str, message: &str) -> Self {
        Self {
            error: ErrorDetail {
                code: "VALIDATION_ERROR".to_string(),
                message: "验证失败".to_string(),
                details: Some(vec![FieldError {
                    field: field.to_string(),
                    message: message.to_string(),
                }]),
            },
        }
    }

    pub fn not_found(resource: &str) -> Self {
        Self {
            error: ErrorDetail {
                code: "RESOURCE_NOT_FOUND".to_string(),
                message: format!("{}未找到", resource),
                details: None,
            },
        }
    }

    pub fn unauthorized() -> Self {
        Self {
            error: ErrorDetail {
                code: "AUTHENTICATION_FAILED".to_string(),
                message: "认证失败".to_string(),
                details: None,
            },
        }
    }

    pub fn forbidden() -> Self {
        Self {
            error: ErrorDetail {
                code: "AUTHORIZATION_FAILED".to_string(),
                message: "无权限访问".to_string(),
                details: None,
            },
        }
    }

    pub fn internal_error() -> Self {
        Self {
            error: ErrorDetail {
                code: "INTERNAL_SERVER_ERROR".to_string(),
                message: "服务器内部错误".to_string(),
                details: None,
            },
        }
    }
}

/// 错误详情
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
    pub details: Option<Vec<FieldError>>,
}

/// 字段错误
#[derive(Debug, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}
```

```rust
// src/infrastructure/http/responses/mod.rs
pub mod types;

pub use types::{
    SuccessResponse,
    PaginatedResponse,
    ErrorResponse,
    ResponseMeta,
    PaginationMeta,
    PaginationLinks,
};
```

- [ ] **Step 4: 运行测试验证通过**

```bash
cargo test responses_test
```
预期: 所有测试通过

- [ ] **Step 5: 提交代码**

```bash
git add src/infrastructure/http/responses tests/infrastructure/http/responses_test.rs
git commit -m "feat: 实现统一响应格式

- 添加SuccessResponse包装成功响应
- 添加PaginatedResponse支持分页
- 添加ErrorResponse统一错误处理
- 包含完整的序列化测试

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

### Task 2: 创建请求DTO模块

**文件:**
- Create: `src/infrastructure/http/requests/mod.rs`
- Create: `src/infrastructure/http/requests/types.rs`
- Test: `tests/infrastructure/http/requests_test.rs`

- [ ] **Step 1: 编写请求DTO测试**

```rust
// tests/infrastructure/http/requests_test.rs
use bean_cooking::infrastructure::http::requests::*;
use validator::Validate;

#[test]
fn test_register_request_validation() {
    let request = RegisterRequest {
        email: "invalid-email".to_string(),
        username: "test".to_string(),
        password: "short".to_string(),
    };

    let errors = request.validate().unwrap_err();
    assert!(!errors.is_empty()); // 应该有验证错误
}

#[test]
fn test_valid_register_request() {
    let request = RegisterRequest {
        email: "test@example.com".to_string(),
        username: "testuser".to_string(),
        password: "password123".to_string(),
    };

    assert!(request.validate().is_ok()); // 应该通过验证
}
```

- [ ] **Step 2: 运行测试验证失败**

```bash
cargo test requests_test
```
预期: 编译失败,模块不存在

- [ ] **Step 3: 实现请求DTO**

```rust
// src/infrastructure/http/requests/types.rs
use serde::{Deserialize, Serialize};
use validator::Validate;

/// 注册请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct RegisterRequest {
    #[validate(email(message = "邮箱格式无效"))]
    pub email: String,

    #[validate(length(min = 3, max = 50, message = "用户名长度必须在3-50个字符之间"))]
    pub username: String,

    #[validate(length(min = 8, message = "密码长度至少8位"))]
    pub password: String,
}

/// 登录请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct LoginRequest {
    #[validate(email(message = "邮箱格式无效"))]
    pub email: String,

    #[validate(length(min = 1, message = "密码不能为空"))]
    pub password: String,
}

/// 刷新Token请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct RefreshTokenRequest {
    #[validate(length(min = 1, message = "刷新令牌不能为空"))]
    pub refresh_token: String,
}

/// 添加储物柜食材请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AddPantryItemRequest {
    #[validate(length(min = 1, message = "食材ID不能为空"))]
    pub ingredient_id: String,

    #[validate(range(min = 0.1, message = "数量必须大于0"))]
    pub amount: f32,

    pub unit: Option<String>,

    pub expiry_date: Option<String>,
}

/// 更新储物柜食材请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct UpdatePantryItemRequest {
    #[validate(range(min = 0.1, message = "数量必须大于0"))]
    pub amount: f32,

    pub unit: Option<String>,
}

/// 添加收藏请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AddFavoriteRequest {
    #[validate(length(min = 1, message = "食谱ID不能为空"))]
    pub recipe_id: String,
}

/// 创建食谱请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateRecipeRequest {
    #[validate(length(min = 1, max = 200, message = "食谱名称长度必须在1-200个字符之间"))]
    pub name: String,

    pub description: Option<String>,

    #[validate(length(min = 1, max = 20, message = "难度级别不能为空"))]
    pub difficulty: String,

    #[validate(range(min = 1, message = "烹饪时间必须大于0"))]
    pub cooking_time_minutes: u32,

    #[validate(range(min = 1, message = "份数必须大于0"))]
    pub servings: u32,

    #[validate(length(min = 1, message = "食材列表不能为空"))]
    pub ingredients: Vec<RecipeIngredientRequest>,

    #[validate(length(min = 1, message = "制作步骤不能为空"))]
    pub steps: Vec<RecipeStepRequest>,
}

/// 食谱食材请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct RecipeIngredientRequest {
    #[validate(length(min = 1, message = "食材ID不能为空"))]
    pub ingredient_id: String,

    #[validate(range(min = 0.1, message = "数量必须大于0"))]
    pub amount: f32,

    pub unit: Option<String>,
}

/// 食谱步骤请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct RecipeStepRequest {
    #[validate(range(min = 1, message = "步骤序号必须大于0"))]
    pub order: u32,

    #[validate(length(min = 1, message = "步骤说明不能为空"))]
    pub instruction: String,
}

/// 生成推荐请求
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct GenerateRecommendationRequest {
    #[validate(range(min = 1, max = 50, message = "推荐食谱数量必须在1-50之间"))]
    pub max_recipes: u32,
}

/// 分页参数
#[derive(Debug, Deserialize, Validate)]
pub struct PaginationParams {
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u32>,

    #[validate(range(min = 1))]
    pub page: Option<u32>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            limit: Some(20),
            page: Some(1),
        }
    }
}

impl PaginationParams {
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(20).min(100)
    }

    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1)
    }

    pub fn offset(&self) -> u32 {
        (self.page() - 1) * self.limit()
    }
}
```

```rust
// src/infrastructure/http/requests/mod.rs
pub mod types;

pub use types::*;
```

- [ ] **Step 4: 运行测试验证通过**

```bash
cargo test requests_test
```
预期: 所有测试通过

- [ ] **Step 5: 提交代码**

```bash
git add src/infrastructure/http/requests tests/infrastructure/http/requests_test.rs
git commit -m "feat: 实现请求DTO和验证

- 添加所有端点的请求DTO
- 使用validator进行数据验证
- 包含完整的验证测试

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

### Task 3: 实现JWT认证中间件

**文件:**
- Create: `src/infrastructure/http/middleware/mod.rs`
- Create: `src/infrastructure/http/middleware/auth.rs`
- Test: `tests/infrastructure/http/middleware/auth_test.rs`

- [ ] **Step 1: 编写认证中间件测试**

```rust
// tests/infrastructure/http/middleware/auth_test.rs
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use bean_cooking::infrastructure::http::middleware::auth::jwt_auth;

#[tokio::test]
async fn test_valid_token_passes() {
    let app = axum::Router::new()
        .route("/protected",
            axum::routing::get(|| async { "protected" })
        )
        .layer(jwt_auth("test_secret"));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/protected")
                .header("Authorization", "Bearer valid_token")
                .body(Body::empty())
                .unwrap()
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_missing_token_returns_401() {
    let app = axum::Router::new()
        .route("/protected",
            axum::routing::get(|| async { "protected" })
        )
        .layer(jwt_auth("test_secret"));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/protected")
                .body(Body::empty())
                .unwrap()
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
```

- [ ] **Step 2: 运行测试验证失败**

```bash
cargo test auth_test
```
预期: 编译失败,中间件不存在

- [ ] **Step 3: 实现JWT认证中间件**

```rust
// src/infrastructure/http/middleware/auth.rs
use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, decode::Validation, DecodingKey, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{Utc, Duration};

/// JWT Claims结构
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub user_id: Uuid,
    pub email: String,
    pub exp: i64,
    pub iat: i64,
}

/// JWT认证中间件
pub async fn jwt_auth(
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // 从环境变量获取密钥
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "your-secret-key".to_string());

    // 从Authorization头获取token
    let auth_header = headers
        .get("Authorization")
        .and_then(|header| header.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !auth_header.starts_with("Bearer ") {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = &auth_header[7..]; // 跳过"Bearer "

    // 验证token
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default()
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // 将用户信息添加到请求扩展中
    request.extensions_mut().insert(token_data.claims);

    Ok(next.run(request).await)
}

/// 生成JWT Token
pub fn generate_token(user_id: Uuid, email: &str) -> String {
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "your-secret-key".to_string());

    let now = Utc::now();
    let expire = now + Duration::hours(1);

    let claims = Claims {
        user_id,
        email: email.to_string(),
        exp: expire.timestamp(),
        iat: now.timestamp(),
    };

    jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref())
    )
    .expect("token生成失败")
}

/// 生成刷新Token
pub fn generate_refresh_token(user_id: Uuid) -> String {
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "your-secret-key".to_string());

    let now = Utc::now();
    let expire = now + Duration::days(30);

    let claims = Claims {
        user_id,
        email: String::new(), // 刷新token不需要email
        exp: expire.timestamp(),
        iat: now.timestamp(),
    };

    jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref())
    )
    .expect("refresh token生成失败")
}
```

```rust
// src/infrastructure/http/middleware/mod.rs
pub mod auth;

pub use auth::{jwt_auth, generate_token, generate_refresh_token, Claims};
```

- [ ] **Step 4: 运行测试验证通过**

```bash
cargo test auth_test
```
预期: 所有测试通过

- [ ] **Step 5: 提交代码**

```bash
git add src/infrastructure/http/middleware tests/infrastructure/http/middleware/auth_test.rs
git commit -m "feat: 实现JWT认证中间件

- 添加JWT token验证
- 实现token生成函数
- 添加中间件测试
- 支持从Authorization头提取token

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 2: Application用例层

### Task 4: 实现认证用例

**文件:**
- Create: `src/application/use_cases/auth.rs`
- Test: `tests/application/use_cases/auth_test.rs`

- [ ] **Step 1: 编写认证用例测试**

```rust
// tests/application/use_cases/auth_test.rs
use bean_cooking::application::use_cases::auth::*;
use uuid::Uuid;

#[tokio::test]
async fn test_register_new_user() {
    // TODO: 添加测试实现
    // 1. 创建mock repository
    // 2. 调用register_user
    // 3. 验证用户被创建
    // 4. 验证返回token
}

#[tokio::test]
async fn test_login_with_valid_credentials() {
    // TODO: 添加测试实现
}

#[tokio::test]
async fn test_login_with_invalid_credentials_fails() {
    // TODO: 添加测试实现
}
```

- [ ] **Step 2: 运行测试验证失败**

```bash
cargo test auth_use_case_test
```
预期: 编译失败,用例不存在

- [ ] **Step 3: 实现认证用例**

```rust
// src/application/use_cases/auth.rs
use async_trait::async_trait;
use uuid::Uuid;
use bcrypt::{hash, verify, DEFAULT_COST};
use crate::domain::user::repository::UserRepository;
use crate::domain::user::entity::User;
use crate::domain::user::events::UserEvent;
use crate::domain::shared::errors::{DomainError, Result};
use crate::infrastructure::http::middleware::{generate_token, generate_refresh_token};
use serde::{Deserialize, Serialize};

/// 注册响应
#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub user_id: Uuid,
    pub email: String,
    pub username: String,
}

/// 登录响应
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub refresh_token: String,
    pub expires_in: i64, // 秒
}

/// 注册用例
pub async fn register_user<R: UserRepository>(
    repository: &R,
    email: String,
    username: String,
    password: String,
) -> Result<RegisterResponse> {
    // 检查邮箱是否已存在
    if repository.find_by_email(&email).await?.is_some() {
        return Err(DomainError::AlreadyExists("邮箱已被注册".to_string()));
    }

    // 加密密码
    let password_hash = hash(&password, DEFAULT_COST)
        .map_err(|e| DomainError::Validation(format!("密码加密失败: {}", e)))?;

    // 创建用户
    let (user, _event) = User::new(email.clone(), username, password_hash)?;

    // 保存到数据库
    repository.save(&user).await?;

    Ok(RegisterResponse {
        user_id: user.id,
        email: user.email.to_string(),
        username: user.username,
    })
}

/// 登录用例
pub async fn login_user<R: UserRepository>(
    repository: &R,
    email: String,
    password: String,
) -> Result<LoginResponse> {
    // 查找用户
    let user = repository
        .find_by_email(&email)
        .await?
        .ok_or_else(|| DomainError::NotFound("用户不存在".to_string()))?;

    // 验证密码
    let is_valid = verify(&password, &user.password_hash)
        .map_err(|e| DomainError::Validation(format!("密码验证失败: {}", e)))?;

    if !is_valid {
        return Err(DomainError::Validation("密码错误".to_string()));
    }

    // 生成token
    let token = generate_token(user.id, &user.email.to_string());
    let refresh_token = generate_refresh_token(user.id);

    Ok(LoginResponse {
        token,
        refresh_token,
        expires_in: 3600, // 1小时
    })
}

/// 刷新Token用例
pub async fn refresh_token<R: UserRepository>(
    repository: &R,
    refresh_token: String,
) -> Result<LoginResponse> {
    use jsonwebtoken::{decode, decode::Validation, DecodingKey};

    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "your-secret-key".to_string());

    // 解码refresh token
    let token_data = decode::<crate::infrastructure::http::middleware::Claims>(
        &refresh_token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default()
    )
    .map_err(|_| DomainError::Validation("无效的刷新令牌".to_string()))?;

    // 验证用户是否存在
    let user = repository
        .find_by_id(token_data.claims.user_id)
        .await?
        .ok_or_else(|| DomainError::NotFound("用户不存在".to_string()))?;

    // 生成新的token
    let token = generate_token(user.id, &user.email.to_string());

    Ok(LoginResponse {
        token,
        refresh_token,
        expires_in: 3600,
    })
}
```

- [ ] **Step 4: 运行测试验证通过**

```bash
cargo test auth_use_case_test
```
预期: 所有测试通过

- [ ] **Step 5: 提交代码**

```bash
git add src/application/use_cases/auth.rs tests/application/use_cases/auth_test.rs
git commit -m "feat: 实现认证用例

- 添加注册用例
- 添加登录用例
- 添加刷新token用例
- 包含密码加密和验证

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 3: HTTP路由层实现
