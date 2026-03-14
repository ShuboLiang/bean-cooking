# Bean Cooking API 设计文档

**日期:** 2026-03-14
**版本:** 1.0
**状态:** 设计阶段

---

## 1. 概述

本文档描述了Bean烹饪应用的RESTful API设计,基于领域驱动设计(DDD)原则,使用Axum框架实现。

### 1.1 设计目标

- 遵循RESTful架构风格
- 实现JWT Bearer Token认证
- 支持部分公开访问(查询公开,修改需认证)
- 使用URL路径版本控制
- 统一的包装响应格式

### 1.2 技术栈

- **Web框架:** Axum 0.7
- **认证:** JWT (jsonwebtoken 9)
- **数据库:** Sea-ORM 1.0
- **序列化:** Serde 1

---

## 2. API架构

### 2.1 基础URL

```
http://localhost:3000/api/v1/{resource}
```

### 2.2 分层架构

```
┌─────────────────────────────────────┐
│     HTTP Layer (Axum Routes)        │  ← REST API端点
├─────────────────────────────────────┤
│   Application Layer (Use Cases)     │  ← 业务用例协调
├─────────────────────────────────────┤
│     Domain Layer (Aggregates)       │  ← 核心业务逻辑
│  - User, Ingredient, Recipe, Rec   │
├─────────────────────────────────────┤
│  Infrastructure Layer (Adapters)    │  ← 数据持久化
└─────────────────────────────────────┘
```

**依赖规则:**
- HTTP Layer → Application Layer
- Application Layer → Domain Layer
- Infrastructure Layer → Domain Layer (实现仓储接口)
- ❌ Domain Layer不依赖任何外层

---

## 3. 统一响应格式

### 3.1 成功响应

```json
{
  "data": {
    "id": "uuid",
    "name": "..."
  },
  "meta": {
    "timestamp": "2024-01-15T10:30:00Z",
    "version": "1.0"
  }
}
```

### 3.2 列表响应(带分页)

```json
{
  "data": [...],
  "meta": {
    "page": 1,
    "limit": 20,
    "total": 100,
    "pages": 5
  },
  "links": {
    "self": "/api/v1/users?page=1",
    "next": "/api/v1/users?page=2",
    "prev": null,
    "first": "/api/v1/users?page=1",
    "last": "/api/v1/users?page=5"
  }
}
```

### 3.3 错误响应

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "验证失败",
    "details": [
      {
        "field": "email",
        "message": "邮箱格式无效"
      }
    ]
  }
}
```

---

## 4. HTTP状态码

| 状态码 | 说明 | 使用场景 |
|--------|------|----------|
| 200 OK | 成功 | GET/PATCH成功 |
| 201 Created | 已创建 | POST创建成功 |
| 204 No Content | 无内容 | DELETE成功 |
| 400 Bad Request | 错误请求 | 请求参数验证失败 |
| 401 Unauthorized | 未认证 | 缺少或无效的token |
| 403 Forbidden | 禁止访问 | 无权限访问资源 |
| 404 Not Found | 未找到 | 资源不存在 |
| 409 Conflict | 冲突 | 资源冲突 |
| 422 Unprocessable Entity | 无法处理 | 业务逻辑验证失败 |
| 500 Internal Server Error | 服务器错误 | 服务器内部错误 |

---

## 5. API端点设计

### 5.1 认证端点 (公开)

#### 用户注册
```
POST /api/v1/auth/register

请求体:
{
  "email": "user@example.com",
  "username": "username",
  "password": "password123"
}

响应 (201):
{
  "data": {
    "id": "uuid",
    "email": "user@example.com",
    "username": "username"
  },
  "meta": {...}
}
```

#### 用户登录
```
POST /api/v1/auth/login

请求体:
{
  "email": "user@example.com",
  "password": "password123"
}

响应 (200):
{
  "data": {
    "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "refresh_token": "...",
    "expires_in": 3600
  },
  "meta": {...}
}
```

#### 刷新Token
```
POST /api/v1/auth/refresh

请求体:
{
  "refresh_token": "..."
}

响应 (200):
{
  "data": {
    "token": "...",
    "expires_in": 3600
  }
}
```

#### 用户登出
```
POST /api/v1/auth/logout
Headers: Authorization: Bearer {token}

响应 (204): No Content
```

---

### 5.2 用户管理 (需认证)

#### 获取当前用户信息
```
GET /api/v1/users/me
Headers: Authorization: Bearer {token}

响应 (200):
{
  "data": {
    "id": "uuid",
    "email": "user@example.com",
    "username": "username",
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

#### 更新当前用户信息
```
PATCH /api/v1/users/me
Headers: Authorization: Bearer {token}

请求体:
{
  "username": "new_username"
}

响应 (200):
{
  "data": {
    "id": "uuid",
    "email": "user@example.com",
    "username": "new_username"
  }
}
```

---

### 5.3 储物柜管理 (需认证)

#### 获取储物柜
```
GET /api/v1/users/me/pantry
Headers: Authorization: Bearer {token}
Query: ?limit=20&page=1

响应 (200):
{
  "data": [
    {
      "ingredient_id": "uuid",
      "ingredient_name": "番茄",
      "amount": 5,
      "unit": "个",
      "expiry_date": "2024-01-20"
    }
  ],
  "meta": {...},
  "links": {...}
}
```

#### 添加食材到储物柜
```
POST /api/v1/users/me/pantry
Headers: Authorization: Bearer {token}

请求体:
{
  "ingredient_id": "uuid",
  "amount": 5,
  "unit": "个",
  "expiry_date": "2024-01-20"
}

响应 (201):
{
  "data": {
    "ingredient_id": "uuid",
    "ingredient_name": "番茄",
    "amount": 5,
    "unit": "个"
  }
}
```

#### 更新储物柜食材
```
PUT /api/v1/users/me/pantry/{ingredient_id}
Headers: Authorization: Bearer {token}

请求体:
{
  "amount": 10,
  "unit": "个"
}

响应 (200):
{
  "data": {
    "ingredient_id": "uuid",
    "amount": 10,
    "unit": "个"
  }
}
```

#### 删除储物柜食材
```
DELETE /api/v1/users/me/pantry/{ingredient_id}
Headers: Authorization: Bearer {token}

响应 (204): No Content
```

---

### 5.4 收藏管理 (需认证)

#### 获取收藏列表
```
GET /api/v1/users/me/favorites
Headers: Authorization: Bearer {token}
Query: ?limit=20&page=1

响应 (200):
{
  "data": [
    {
      "recipe_id": "uuid",
      "recipe_name": "番茄炒蛋",
      "created_at": "2024-01-15T10:30:00Z"
    }
  ],
  "meta": {...},
  "links": {...}
}
```

#### 添加收藏
```
POST /api/v1/users/me/favorites
Headers: Authorization: Bearer {token}

请求体:
{
  "recipe_id": "uuid"
}

响应 (201):
{
  "data": {
    "recipe_id": "uuid",
    "recipe_name": "番茄炒蛋"
  }
}
```

#### 删除收藏
```
DELETE /api/v1/users/me/favorites/{recipe_id}
Headers: Authorization: Bearer {token}

响应 (204): No Content
```

---

### 5.5 食材库 (公开)

#### 获取食材列表
```
GET /api/v1/ingredients
Query: ?limit=20&page=1&category=蔬菜&q=番茄

响应 (200):
{
  "data": [
    {
      "id": "uuid",
      "name": "番茄",
      "category": "蔬菜",
      "shelf_life_days": 7,
      "nutrition_info": {...}
    }
  ],
  "meta": {...},
  "links": {...}
}
```

#### 获取食材详情
```
GET /api/v1/ingredients/{id}

响应 (200):
{
  "data": {
    "id": "uuid",
    "name": "番茄",
    "category": "蔬菜",
    "shelf_life_days": 7,
    "nutrition_info": {
      "calories": 18,
      "protein": 0.9,
      "fat": 0.2,
      "carbohydrates": 3.9
    },
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

#### 获取食材分类
```
GET /api/v1/ingredients/categories

响应 (200):
{
  "data": [
    "蔬菜",
    "肉类",
    "海鲜",
    "蛋奶",
    "调料",
    "主食",
    "水果",
    "其他"
  ]
}
```

---

### 5.6 食谱管理

#### 获取食谱列表 (公开)
```
GET /api/v1/recipes
Query: ?limit=20&page=1&difficulty=简单&cooking_time_max=30

响应 (200):
{
  "data": [
    {
      "id": "uuid",
      "name": "番茄炒蛋",
      "description": "简单经典的家常菜",
      "difficulty": "简单",
      "cooking_time_minutes": 15,
      "servings": 2
    }
  ],
  "meta": {...},
  "links": {...}
}
```

#### 获取食谱详情 (公开)
```
GET /api/v1/recipes/{id}

响应 (200):
{
  "data": {
    "id": "uuid",
    "name": "番茄炒蛋",
    "description": "简单经典的家常菜",
    "difficulty": "简单",
    "cooking_time_minutes": 15,
    "servings": 2,
    "ingredients": [
      {
        "ingredient_id": "uuid",
        "ingredient_name": "番茄",
        "amount": 2,
        "unit": "个"
      }
    ],
    "steps": [
      {
        "order": 1,
        "instruction": "将番茄洗净切块"
      }
    ],
    "created_by": "uuid",
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T10:30:00Z"
  }
}
```

#### 创建食谱 (需认证)
```
POST /api/v1/recipes
Headers: Authorization: Bearer {token}

请求体:
{
  "name": "番茄炒蛋",
  "description": "简单经典的家常菜",
  "difficulty": "简单",
  "cooking_time_minutes": 15,
  "servings": 2,
  "ingredients": [...],
  "steps": [...]
}

响应 (201):
{
  "data": {
    "id": "uuid",
    "name": "番茄炒蛋",
    ...
  }
}
```

#### 更新食谱 (需认证,仅创建者)
```
PATCH /api/v1/recipes/{id}
Headers: Authorization: Bearer {token}

请求体:
{
  "description": "更新后的描述"
}

响应 (200):
{
  "data": {
    "id": "uuid",
    "name": "番茄炒蛋",
    "description": "更新后的描述"
  }
}
```

#### 删除食谱 (需认证,仅创建者)
```
DELETE /api/v1/recipes/{id}
Headers: Authorization: Bearer {token}

响应 (204): No Content
```

---

### 5.7 推荐系统 (需认证)

#### 生成推荐
```
POST /api/v1/recommendations/generate
Headers: Authorization: Bearer {token}

请求体:
{
  "max_recipes": 10
}

响应 (201):
{
  "data": {
    "id": "uuid",
    "available_ingredients": ["uuid1", "uuid2"],
    "matched_recipes": [
      {
        "recipe_id": "uuid",
        "recipe_name": "番茄炒蛋",
        "match_score": 0.95,
        "missing_ingredients": []
      }
    ],
    "ai_suggestions": {
      "summary": "基于你储物柜中的食材,你可以制作...",
      "tips": ["...", "..."]
    }
  }
}
```

#### 获取推荐历史
```
GET /api/v1/recommendations
Headers: Authorization: Bearer {token}
Query: ?limit=20&page=1

响应 (200):
{
  "data": [...],
  "meta": {...},
  "links": {...}
}
```

#### 获取推荐详情
```
GET /api/v1/recommendations/{id}
Headers: Authorization: Bearer {token}

响应 (200):
{
  "data": {
    "id": "uuid",
    "available_ingredients": [...],
    "matched_recipes": [...],
    "ai_suggestions": {...},
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

---

## 6. 查询参数规范

### 6.1 分页
```
?limit=20&page=1
```
- `limit`: 每页数量(默认20,最大100)
- `page`: 页码(从1开始)

### 6.2 排序
```
?sort=-created_at,name
```
- `-`表示降序
- 支持多字段排序

### 6.3 过滤
```
?category=蔬菜&difficulty=简单
```

### 6.4 搜索
```
?q=番茄
```

---

## 7. 认证机制

### 7.1 JWT Token格式

```json
{
  "header": {
    "alg": "HS256",
    "typ": "JWT"
  },
  "payload": {
    "user_id": "uuid",
    "email": "user@example.com",
    "exp": 1705319400,
    "iat": 1705315800
  }
}
```

### 7.2 Token使用

```bash
# 在请求头中携带token
GET /api/v1/users/me
Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...
```

### 7.3 Token刷新策略

- Access Token有效期: 1小时
- Refresh Token有效期: 30天
- 客户端应在Access Token过期前使用Refresh Token刷新

---

## 8. 错误处理

### 8.1 错误码规范

| 错误码 | 说明 |
|--------|------|
| VALIDATION_ERROR | 请求参数验证失败 |
| AUTHENTICATION_FAILED | 认证失败 |
| AUTHORIZATION_FAILED | 授权失败 |
| RESOURCE_NOT_FOUND | 资源不存在 |
| RESOURCE_ALREADY_EXISTS | 资源已存在 |
| INTERNAL_SERVER_ERROR | 服务器内部错误 |

### 8.2 错误响应示例

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "验证失败",
    "details": [
      {
        "field": "email",
        "message": "邮箱格式无效"
      },
      {
        "field": "password",
        "message": "密码长度至少8位"
      }
    ]
  }
}
```

---

## 9. 文件结构

```
src/
├── infrastructure/
│   └── http/
│       ├── routes/
│       │   ├── mod.rs
│       │   ├── auth.rs
│       │   ├── users.rs
│       │   ├── ingredients.rs
│       │   ├── recipes.rs
│       │   └── recommendations.rs
│       ├── middleware/
│       │   ├── mod.rs
│       │   ├── auth.rs          # JWT认证中间件
│       │   └── pagination.rs    # 分页处理
│       ├── responses/
│       │   ├── mod.rs
│       │   └── types.rs         # 统一响应格式
│       └── requests/
│           ├── mod.rs
│           └── types.rs         # 请求DTO
└── application/
    └── use_cases/
         ├── auth.rs
         ├── user_management.rs
         ├── recipe_management.rs
         └── recommendation.rs
```

---

## 10. 安全考虑

### 10.1 认证安全
- 密码使用bcrypt加密
- JWT使用HMAC SHA256签名
- Token存储在HttpOnly Cookie中(推荐)

### 10.2 输入验证
- 所有输入必须验证
- 防止SQL注入(使用参数化查询)
- 防止XSS攻击(转义输出)

### 10.3 速率限制
- 登录端点: 5次/分钟
- API端点: 100次/分钟/用户

---

## 11. 版本控制

当前版本: v1

未来不兼容的更改将创建新版本(v2),旧版本维护6个月后废弃。

---

## 12. 测试策略

### 12.1 单元测试
- 每个use case的单元测试
- 覆盖率目标: 80%+

### 12.2 集成测试
- API端点的集成测试
- 使用test数据库

### 12.3 性能测试
- 关键端点的性能测试
- 目标: p95 < 200ms

---

## 附录A: OpenAPI规范

待实施完成后生成。

---

## 附录B: 变更日志

| 日期 | 版本 | 变更内容 |
|------|------|----------|
| 2024-01-15 | 1.0 | 初始设计 |
