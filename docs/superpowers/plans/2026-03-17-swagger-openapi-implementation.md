# Swagger/OpenAPI 文档集成实施计划

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为 Bean Cooking 项目添加 Swagger UI，支持中文 API 文档和 JWT 认证测试

**Architecture:** 使用 utoipa 库通过宏自动生成 OpenAPI 规范，集成 utoipa-swagger-ui 提供 `/swagger` 路由

**Tech Stack:** Rust, Axum, utoipa 5.x, utoipa-swagger-ui 8.x

---

## 文件结构

| 文件 | 操作 | 说明 |
|------|------|------|
| `Cargo.toml` | 修改 | 添加 utoipa 依赖 |
| `src/lib.rs` | 修改 | 添加 OpenApi 配置 |
| `src/domain/ingredient/entity.rs` | 修改 | 添加 ToSchema 宏 |
| `src/domain/ingredient/value_objects.rs` | 修改 | 添加 ToSchema 宏 |
| `src/infrastructure/http/ingredient_handler.rs` | 修改 | 添加 utoipa::path 宏和 ToSchema |
| `src/infrastructure/http/routes.rs` | 修改 | 集成 Swagger UI 路由 |

---

## Chunk 1: 添加依赖和配置

### Task 1: 添加 utoipa 依赖

**Files:**
- Modify: `Cargo.toml`

- [ ] **Step 1: 添加 utoipa 依赖到 Cargo.toml**

在 `[dependencies]` 部分添加：

```toml
# OpenAPI / Swagger
utoipa = "5"
utoipa-swagger-ui = { version = "8", features = ["axum"] }
```

- [ ] **Step 2: 验证依赖编译**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo check`
Expected: 编译成功，无错误

- [ ] **Step 3: 提交依赖更改**

```bash
git add Cargo.toml Cargo.lock
git commit -m "feat: 添加 utoipa 和 utoipa-swagger-ui 依赖

Co-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>"
```

---

### Task 2: 配置 OpenApi 结构

**Files:**
- Modify: `src/lib.rs`

- [ ] **Step 1: 添加 OpenApi 配置到 lib.rs**

修改 `src/lib.rs`，添加 utoipa 导出和 OpenApi 配置：

```rust
pub mod domain;
pub mod application;
pub mod infrastructure;

// 导出 OpenAPI 文档
pub use utoipa::OpenApi;
```

- [ ] **Step 2: 验证编译**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo check`
Expected: 编译成功

- [ ] **Step 3: 提交更改**

```bash
git add src/lib.rs
git commit -m "feat: 添加 utoipa OpenApi 导出

Co-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>"
```

---

## Chunk 2: 为领域模型添加 Schema

### Task 3: 为 Ingredient 实体添加 ToSchema

**Files:**
- Modify: `src/domain/ingredient/entity.rs`
- Modify: `src/domain/ingredient/value_objects.rs`

- [ ] **Step 1: 修改 entity.rs 添加 ToSchema 宏**

修改 `src/domain/ingredient/entity.rs`：

```rust
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;  // 添加导入
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::ingredient::value_objects::NutritionInfo;
use crate::domain::shared::errors::Result;

/// 食材实体
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]  // 添加 ToSchema
pub struct Ingredient {
    /// 食材唯一标识
    pub id: Uuid,
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: String,
    /// 保质期（天）
    pub shelf_life_days: Option<u32>,
    /// 营养信息
    pub nutrition_info: Option<NutritionInfo>,
    /// 创建者ID
    pub created_by: Uuid,
    /// 是否公开
    pub is_public: bool,
    /// 创建时间
    pub created_at: DateTime<Utc>,
}

/// 食材分类枚举
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]  // 添加 ToSchema
pub enum IngredientCategory {
    蔬菜,
    肉类,
    海鲜,
    蛋奶,
    调料,
    主食,
    水果,
    其他,
}

// ... 其余代码保持不变
```

- [ ] **Step 2: 修改 value_objects.rs 添加 ToSchema 宏**

首先读取当前文件内容，然后添加 ToSchema：

```rust
// 在文件开头添加 utoipa 导入
use utoipa::ToSchema;

// 为 NutritionInfo 添加 ToSchema
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NutritionInfo {
    // ...
}
```

- [ ] **Step 3: 验证编译**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo check`
Expected: 编译成功

- [ ] **Step 4: 提交更改**

```bash
git add src/domain/ingredient/entity.rs src/domain/ingredient/value_objects.rs
git commit -m "feat: 为 Ingredient 实体和值对象添加 ToSchema 宏

Co-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>"
```

---

## Chunk 3: 为 Handler 添加 API 文档注解

### Task 4: 为 ingredient_handler 添加 OpenAPI 注解

**Files:**
- Modify: `src/infrastructure/http/ingredient_handler.rs`

- [ ] **Step 1: 添加 utoipa 导入和修改 DTO**

修改 `src/infrastructure/http/ingredient_handler.rs`，添加导入：

```rust
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;  // 添加
use uuid::Uuid;

// ... 其他导入
```

- [ ] **Step 2: 为 Request DTO 添加 ToSchema 和中文描述**

```rust
/// 创建食材请求
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateIngredientRequest {
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: String,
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
    pub category: Option<String>,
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
```

- [ ] **Step 3: 为 ApiError 添加 ToSchema**

```rust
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
```

- [ ] **Step 4: 为 Handler 方法添加 utoipa::path 宏**

为每个 handler 添加 `#[utoipa::path]` 宏：

```rust
impl<R: IngredientRepository + Clone> IngredientHandler<R> {
    // ... new() 方法保持不变

    /// 创建新食材
    #[utoipa::path(
        post,
        path = "/api/ingredients",
        request_body = CreateIngredientRequest,
        responses(
            (status = 200, description = "创建成功", body = Ingredient),
            (status = 400, description = "请求参数错误"),
            (status = 401, description = "未认证")
        ),
        security(
            ("bearer_auth" = [])
        ),
        tag = "食材管理"
    )]
    pub async fn create_ingredient(
        // ... 保持不变
    ) -> Result<Json<Ingredient>, ApiError> {
        // ... 保持不变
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
            (status = 200, description = "更新成功", body = Ingredient),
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
        // ... 保持不变
    ) -> Result<Json<Ingredient>, ApiError> {
        // ... 保持不变
    }

    /// 删除食材
    #[utoipa::path(
        delete,
        path = "/api/ingredients/{id}",
        params(
            ("id" = Uuid, Path, description = "食材ID")
        ),
        responses(
            (status = 204, description = "删除成功"),
            (status = 401, description = "未认证"),
            (status = 404, description = "食材不存在")
        ),
        security(
            ("bearer_auth" = [])
        ),
        tag = "食材管理"
    )]
    pub async fn delete_ingredient(
        // ... 保持不变
    ) -> Result<StatusCode, ApiError> {
        // ... 保持不变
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
            (status = 200, description = "切换成功", body = Ingredient),
            (status = 401, description = "未认证"),
            (status = 404, description = "食材不存在")
        ),
        security(
            ("bearer_auth" = [])
        ),
        tag = "食材管理"
    )]
    pub async fn toggle_visibility(
        // ... 保持不变
    ) -> Result<Json<Ingredient>, ApiError> {
        // ... 保持不变
    }

    /// 获取单个食材
    #[utoipa::path(
        get,
        path = "/api/ingredients/{id}",
        params(
            ("id" = Uuid, Path, description = "食材ID")
        ),
        responses(
            (status = 200, description = "获取成功", body = Ingredient),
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
        // ... 保持不变
    ) -> Result<Json<Ingredient>, ApiError> {
        // ... 保持不变
    }

    /// 获取食材列表
    #[utoipa::path(
        get,
        path = "/api/ingredients",
        responses(
            (status = 200, description = "获取成功", body = Vec<Ingredient>),
            (status = 401, description = "未认证")
        ),
        security(
            ("bearer_auth" = [])
        ),
        tag = "食材管理"
    )]
    pub async fn list_ingredients(
        // ... 保持不变
    ) -> Result<Json<Vec<Ingredient>>, ApiError> {
        // ... 保持不变
    }
}
```

- [ ] **Step 5: 验证编译**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo check`
Expected: 编译成功

- [ ] **Step 6: 提交更改**

```bash
git add src/infrastructure/http/ingredient_handler.rs
git commit -m "feat: 为食材 API 添加 OpenAPI 文档注解

Co-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>"
```

---

## Chunk 4: 集成 Swagger UI 路由

### Task 5: 创建 OpenAPI 文档结构并集成 Swagger UI

**Files:**
- Modify: `src/infrastructure/http/routes.rs`

- [ ] **Step 1: 修改 routes.rs 添加 OpenAPI 配置**

修改 `src/infrastructure/http/routes.rs`：

```rust
use axum::{
    routing::{get, post, put, patch, delete},
    Router,
};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;  // 添加
use utoipa_swagger_ui::SwaggerUi;  // 添加

use crate::infrastructure::persistence::{
    IngredientRepositoryImpl, RecipeRepositoryImpl, UserRepositoryImpl,
};
use crate::infrastructure::http::{
    ingredient_handler::IngredientHandler,
    auth_middleware::{AuthState, jwt_auth_middleware},
};
use crate::infrastructure::config::JwtConfig;
use crate::domain::ingredient::entity::Ingredient;  // 添加
use crate::infrastructure::http::ingredient_handler::{  // 添加
    CreateIngredientRequest,
    UpdateIngredientRequest,
    ToggleVisibilityRequest,
};

// ... AppState 保持不变

/// OpenAPI 文档配置
#[derive(OpenApi)]
#[openapi(
    paths(
        IngredientHandler::create_ingredient,
        IngredientHandler::update_ingredient,
        IngredientHandler::delete_ingredient,
        IngredientHandler::toggle_visibility,
        IngredientHandler::get_ingredient,
        IngredientHandler::list_ingredients,
    ),
    components(
        schemas(
            Ingredient,
            CreateIngredientRequest,
            UpdateIngredientRequest,
            ToggleVisibilityRequest,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "食材管理", description = "食材相关 API")
    )
)]
struct ApiDoc;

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

/// 创建所有路由
pub fn create_routes(state: AppState) -> Router {
    let ingredient_handler = state.ingredient_handler.clone();
    let auth_state = state.auth_state.clone();

    // 公开路由（不需要认证）
    let public_routes = Router::new()
        // 健康检查
        .route("/health", get(|| async { "OK" }))
        // 用户认证
        .route("/api/auth/register", post(register_user))
        .route("/api/auth/login", post(login_user));

    // 需要认证的路由
    let protected_routes = Router::new()
        // 食材管理
        .route("/api/ingredients", post(IngredientHandler::create_ingredient))
        .route("/api/ingredients", get(IngredientHandler::list_ingredients))
        .route("/api/ingredients/:id", get(IngredientHandler::get_ingredient))
        .route("/api/ingredients/:id", put(IngredientHandler::update_ingredient))
        .route("/api/ingredients/:id", delete(IngredientHandler::delete_ingredient))
        .route("/api/ingredients/:id/visibility", patch(IngredientHandler::toggle_visibility))
        // 菜谱管理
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
        // Swagger UI
        .merge(SwaggerUi::new("/swagger")
            .url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

// ... Handler 函数保持不变
```

- [ ] **Step 2: 验证编译**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo check`
Expected: 编译成功

- [ ] **Step 3: 提交更改**

```bash
git add src/infrastructure/http/routes.rs
git commit -m "feat: 集成 Swagger UI 和 OpenAPI 文档

- 添加 /swagger 路由访问 Swagger UI
- 配置 JWT Bearer 认证支持
- 所有 API 文档使用中文描述

Co-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>"
```

---

## Chunk 5: 验证和测试

### Task 6: 编译并运行测试

- [ ] **Step 1: 完整编译检查**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo build`
Expected: 编译成功，无错误

- [ ] **Step 2: 运行现有测试**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo test`
Expected: 所有测试通过

- [ ] **Step 3: 启动服务器验证 Swagger UI**

Run: `cd "C:\Users\liangshubo\Desktop\bean-cooking" && cargo run`

然后访问：
- Swagger UI: http://localhost:3000/swagger
- OpenAPI JSON: http://localhost:3000/api-docs/openapi.json

Expected:
- Swagger UI 正常显示
- 所有食材管理 API 显示在文档中
- "Authorize" 按钮可用
- 所有描述为中文

- [ ] **Step 4: 最终提交（如有遗漏）**

```bash
git status
# 如果有未提交的更改
git add -A
git commit -m "chore: 完善 Swagger 集成

Co-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>"
```

---

## 完成检查清单

- [ ] 访问 `/swagger` 显示 Swagger UI
- [ ] 所有食材管理 API 显示在文档中
- [ ] "Authorize" 按钮可用，支持输入 JWT token
- [ ] 使用 token 后可直接测试认证接口
- [ ] 所有描述使用中文
- [ ] 所有现有测试通过
