# Swagger/OpenAPI 文档集成设计

## 概述

为 Bean Cooking 项目添加 Swagger UI 界面，支持中文 API 文档和 JWT Bearer Token 认证测试。

## 技术选型

| 库 | 版本 | 用途 |
|---|---|---|
| utoipa | 5.x | OpenAPI 规范生成（通过宏） |
| utoipa-swagger-ui | 8.x | Swagger UI 界面 |
| utoipa-axum | 0.1.x | Axum 集成支持 |

## 访问路径

- **Swagger UI**: `GET /swagger` - 交互式 API 文档界面
- **OpenAPI JSON**: `GET /api-docs/openapi.json` - 原始 OpenAPI 规范

## 认证配置

- 类型: Bearer Token (JWT)
- 在 Swagger UI 中显示 "Authorize" 按钮
- 用户可输入 token 测试需要认证的接口

## 实现范围

### 1. 需要添加 Schema 的结构体

**Request DTO** (在 `ingredient_handler.rs`):
- `CreateIngredientRequest` - 创建食材请求
- `UpdateIngredientRequest` - 更新食材请求
- `ToggleVisibilityRequest` - 切换可见性请求

**Response** (在 `domain/ingredient/entity.rs`):
- `Ingredient` - 食材实体

**错误响应**:
- `ApiError` - API 错误响应

### 2. 需要添加 Path 注解的接口

| 方法 | 路径 | 说明 |
|---|---|---|
| POST | /api/auth/register | 用户注册 |
| POST | /api/auth/login | 用户登录 |
| GET | /api/ingredients | 获取食材列表 |
| POST | /api/ingredients | 创建食材 |
| GET | /api/ingredients/:id | 获取单个食材 |
| PUT | /api/ingredients/:id | 更新食材 |
| DELETE | /api/ingredients/:id | 删除食材 |
| PATCH | /api/ingredients/:id/visibility | 切换可见性 |

### 3. 文件修改清单

1. **Cargo.toml** - 添加 utoipa 依赖
2. **src/lib.rs** - 配置 OpenApi 结构
3. **src/infrastructure/http/ingredient_handler.rs** - 添加 Schema 和 Path 宏
4. **src/domain/ingredient/entity.rs** - 添加 ToSchema 宏
5. **src/infrastructure/http/routes.rs** - 集成 Swagger UI 路由

## 示例代码结构

```rust
// DTO 示例
#[derive(Deserialize, ToSchema)]
pub struct CreateIngredientRequest {
    /// 食材名称
    pub name: String,
    /// 分类
    pub category: String,
    /// 保质期（天）
    pub shelf_life_days: Option<u32>,
}

// Handler 示例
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
pub async fn create_ingredient(...) -> Result<Json<Ingredient>, ApiError> {
    // ...
}
```

## 文档语言

所有 API 描述、参数说明使用中文，例如：
- `description = "创建新食材"`
- `tag = "食材管理"`

## 成功标准

- [ ] 访问 `/swagger` 显示 Swagger UI
- [ ] 所有食材管理 API 显示在文档中
- [ ] "Authorize" 按钮可用，支持输入 JWT token
- [ ] 使用 token 后可直接测试认证接口
- [ ] 所有描述使用中文
