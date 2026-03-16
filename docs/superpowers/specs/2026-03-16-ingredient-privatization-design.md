# 食材私有化设计方案

> **创建日期**: 2026-03-16
> **状态**: 设计阶段
> **作者**: Claude + 用户协作

## 1. 概述

### 1.1 目标

将食材系统从公开共享改为用户私有,每个用户维护独立的食材库,支持可选的公开分享功能。

### 1.2 核心需求

- ✅ 食材完全私有化 - 每个用户维护自己的独立食材库
- ✅ 清空现有数据 - 删除所有现有食材,从零开始
- ✅ 菜谱与食材绑定 - 菜谱只能使用创建者自己的食材
- ✅ 库存快速创建 - 添加库存时可快速创建食材
- ✅ 完全私有的推荐 - 推荐系统只匹配用户自己的菜谱
- ✅ 可选的公开分享 - 食材默认私有,可选择性公开给其他用户

### 1.3 实现方案

**方案 A: 单表 + 公开标识** (已采用)

- 在 `ingredients` 表添加 `created_by` 字段(用户ID)
- 添加 `is_public` 布尔字段(默认 false)
- 查询时过滤: `created_by = 当前用户 OR is_public = true`

## 2. 数据库架构设计

### 2.1 ingredients 表结构变更

```sql
-- migrations/002_add_user_isolation_to_ingredients.up.sql

-- 步骤1: 清空现有数据(用户要求重新开始)
DELETE FROM recipe_ingredients;
DELETE FROM recipes;
DELETE FROM user_pantries;
DELETE FROM ingredients;

-- 步骤2: 添加用户关联字段
ALTER TABLE ingredients
ADD COLUMN created_by UUID NOT NULL COMMENT '食材创建者ID';

-- 步骤3: 添加公开标识字段
ALTER TABLE ingredients
ADD COLUMN is_public BOOLEAN DEFAULT FALSE COMMENT '是否公开给其他用户';

-- 步骤4: 添加外键约束
ALTER TABLE ingredients
ADD CONSTRAINT fk_ingredients_user
FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE CASCADE;

-- 步骤5: 添加索引(查询优化)
CREATE INDEX idx_ingredients_created_by ON ingredients(created_by);
CREATE INDEX idx_ingredients_is_public ON ingredients(is_public);
CREATE INDEX idx_ingredients_public_visible ON ingredients(is_public, created_by);

-- 步骤6: 添加唯一约束(同一用户不能有重名食材)
ALTER TABLE ingredients
ADD CONSTRAINT uk_user_ingredient_name
UNIQUE KEY (created_by, name);
```

### 2.2 数据完整性保证

- **外键约束**: 确保食材必须有创建者
- **级联删除**: 用户删除时,其食材自动删除
- **唯一约束**: 同一用户不能创建重名食材
- **索引优化**: 支持按用户查询和公开食材查询

## 3. 领域模型设计

### 3.1 Ingredient 实体修改

```rust
// src/domain/ingredient/entity.rs

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::ingredient::value_objects::NutritionInfo;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfo>,
    pub created_by: Uuid,           // 新增: 创建者ID
    pub is_public: bool,            // 新增: 是否公开
    pub created_at: DateTime<Utc>,
}

impl Ingredient {
    /// 创建新的私有食材
    pub fn new(
        name: String,
        category: String,
        shelf_life_days: Option<u32>,
        nutrition_info: Option<NutritionInfo>,
        created_by: Uuid,
    ) -> Result<Self> {
        // 验证食材名称
        if name.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "食材名称不能为空".to_string()
            ));
        }

        Ok(Self {
            id: Uuid::new_v4(),
            name,
            category,
            shelf_life_days,
            nutrition_info,
            created_by,
            is_public: false,  // 默认私有
            created_at: Utc::now(),
        })
    }

    /// 将食材设为公开
    pub fn make_public(&mut self) {
        self.is_public = true;
    }

    /// 将食材设为私有
    pub fn make_private(&mut self) {
        self.is_public = false;
    }

    /// 检查用户是否可以查看此食材
    pub fn can_view(&self, user_id: Uuid) -> bool {
        self.created_by == user_id || self.is_public
    }

    /// 检查用户是否可以修改此食材
    pub fn can_edit(&self, user_id: Uuid) -> bool {
        self.created_by == user_id
    }
}
```

### 3.2 Repository 接口修改

```rust
// src/domain/ingredient/repository.rs

use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::ingredient::entity::Ingredient;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait IngredientRepository: Send + Sync {
    /// 根据ID查找食材(检查权限)
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>>;

    /// 查找用户可见的所有食材(用户的私有食材 + 公开食材)
    async fn find_visible_by_user(&self, user_id: Uuid) -> Result<Vec<Ingredient>>;

    /// 查找用户创建的所有食材(仅私有)
    async fn find_by_creator(&self, user_id: Uuid) -> Result<Vec<Ingredient>>;

    /// 查找所有公开食材
    async fn find_public(&self) -> Result<Vec<Ingredient>>;

    /// 保存食材
    async fn save(&self, ingredient: &Ingredient) -> Result<()>;

    /// 删除食材
    async fn delete(&self, id: Uuid) -> Result<()>;

    /// 检查食材名称是否已存在(针对同一用户)
    async fn exists_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<bool>;
}
```

## 4. 应用层设计

### 4.1 命令定义

```rust
// src/application/ingredient/commands.rs

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 创建食材命令
#[derive(Debug, Deserialize)]
pub struct CreateIngredientCommand {
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoInput>,
    pub user_id: Uuid,  // 从认证上下文获取
}

/// 快速创建食材并添加到库存(用户需求:一步完成)
#[derive(Debug, Deserialize)]
pub struct QuickCreateAndAddToPantryCommand {
    pub ingredient_name: String,
    pub category: String,
    pub amount: f64,
    pub unit: String,
    pub user_id: Uuid,
}

/// 切换食材公开状态命令
#[derive(Debug, Deserialize)]
pub struct ToggleIngredientVisibilityCommand {
    pub ingredient_id: Uuid,
    pub is_public: bool,
    pub user_id: Uuid,
}

/// 删除食材命令
#[derive(Debug, Deserialize)]
pub struct DeleteIngredientCommand {
    pub ingredient_id: Uuid,
    pub user_id: Uuid,
}

// 辅助类型
#[derive(Debug, Deserialize)]
pub struct NutritionInfoInput {
    pub calories_per_100g: Option<f64>,
    pub protein: Option<f64>,
    pub fat: Option<f64>,
    pub carbohydrates: Option<f64>,
}
```

### 4.2 查询定义

```rust
// src/application/ingredient/queries.rs

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 查询用户可见食材列表
#[derive(Debug, Deserialize)]
pub struct GetVisibleIngredientsQuery {
    pub user_id: Uuid,
    pub include_public: bool,  // 是否包含公开食材
}

/// 查询用户创建的食材列表
#[derive(Debug, Deserialize)]
pub struct GetUserIngredientsQuery {
    pub user_id: Uuid,
}

/// 食材详情响应
#[derive(Debug, Serialize)]
pub struct IngredientDetailResponse {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub is_public: bool,
    pub created_by: Uuid,
    pub is_owner: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
```

## 5. API 层设计

### 5.1 REST API 端点

| 方法 | 路径 | 描述 | 权限 |
|------|------|------|------|
| POST | `/api/v1/ingredients` | 创建食材 | 需要登录 |
| GET | `/api/v1/ingredients?include_public=true` | 获取可见食材列表 | 需要登录 |
| GET | `/api/v1/ingredients/mine` | 获取我的食材列表 | 需要登录 |
| GET | `/api/v1/ingredients/:id` | 获取食材详情 | 需要登录 |
| PUT | `/api/v1/ingredients/:id` | 更新食材 | 需要登录+所有者 |
| PATCH | `/api/v1/ingredients/:id/visibility` | 切换公开状态 | 需要登录+所有者 |
| DELETE | `/api/v1/ingredients/:id` | 删除食材 | 需要登录+所有者 |
| POST | `/api/v1/ingredients/quick-create-add-to-pantry` | 快速创建并添加到库存 | 需要登录 |

### 5.2 权限验证

- **JWT 认证中间件**: 所有请求必须携带有效的 JWT token
- **用户 ID 注入**: 从 token 解析用户ID并注入请求上下文
- **所有权检查**: 修改/删除操作验证 `ingredient.created_by == user_id`
- **可见性检查**: 查询操作应用 `created_by = user_id OR is_public = true` 过滤

### 5.3 错误响应格式

```json
{
  "error": {
    "code": "FORBIDDEN",
    "message": "无权访问此食材",
    "details": null
  }
}
```

## 6. 菜谱与库存集成

### 6.1 Recipe 实体修改

菜谱添加食材时,验证食材必须与菜谱属于同一用户:

```rust
pub fn validate_ingredients_ownership(
    &self,
    user_id: Uuid,
    ingredient_repository: &dyn IngredientRepository,
) -> Result<()> {
    for recipe_ingredient in &self.ingredients {
        let ingredient = ingredient_repository
            .find_by_id(recipe_ingredient.ingredient_id)
            .await?
            .ok_or(DomainError::NotFound("食材不存在".to_string()))?;

        if ingredient.created_by != user_id {
            return Err(DomainError::Forbidden(
                format!("食材 {} 不属于当前用户", ingredient.name)
            ));
        }
    }
    Ok(())
}
```

### 6.2 User 实体修改(快速创建功能)

```rust
pub fn quick_create_and_add_to_pantry(
    &mut self,
    ingredient_name: String,
    category: String,
    amount: f64,
    unit: String,
) -> (Ingredient, PantryItem, UserEvent) {
    let ingredient = Ingredient {
        id: Uuid::new_v4(),
        name: ingredient_name.clone(),
        category,
        shelf_life_days: None,
        nutrition_info: None,
        created_by: self.id,
        is_public: false,
        created_at: Utc::now(),
    };

    let pantry_item = PantryItem {
        ingredient_id: ingredient.id,
        amount,
        unit,
        expires_at: None,
    };

    self.pantry.push(pantry_item.clone());

    (ingredient, pantry_item, UserEvent::IngredientQuickCreatedAndAddedToPantry {
        user_id: self.id,
        ingredient_id: ingredient.id,
        ingredient_name,
    })
}
```

## 7. 测试策略

### 7.1 单元测试覆盖

- ✅ 食材创建成功/失败场景
- ✅ 公开/私有状态切换
- ✅ 权限检查(`can_view`, `can_edit`)
- ✅ 库存快速创建功能
- ✅ 重复名称检测

### 7.2 集成测试覆盖

- ✅ 创建食材用例(包含重复检测)
- ✅ 切换公开状态用例
- ✅ 权限验证用例
- ✅ 菜谱食材所有权验证

### 7.3 API 测试覆盖

- ✅ 创建食材 API(成功/失败)
- ✅ 无认证访问拒绝
- ✅ 跨用户访问拒绝
- ✅ 公开食材可见性测试

## 8. 数据迁移计划

### 8.1 迁移步骤

1. **备份数据库** (可选,因为要清空)
2. **执行 UP 迁移**:
   ```bash
   sqlx migrate run --database-url=mysql://...
   ```
3. **验证迁移**: 确认表结构和索引创建成功
4. **回滚测试**: 验证 DOWN 迁移可以正常回滚

### 8.2 回滚策略

```sql
-- migrations/002_add_user_isolation_to_ingredients.down.sql

ALTER TABLE ingredients DROP FOREIGN KEY fk_ingredients_user;
ALTER TABLE ingredients DROP COLUMN created_by;
ALTER TABLE ingredients DROP COLUMN is_public;
DROP INDEX idx_ingredients_created_by;
DROP INDEX idx_ingredients_is_public;
DROP INDEX idx_ingredients_public_visible;
ALTER TABLE ingredients DROP CONSTRAINT uk_user_ingredient_name;
```

## 9. 实施顺序

1. **数据库迁移** (1天)
   - 创建迁移文件
   - 测试迁移和回滚
   - 执行迁移

2. **领域层修改** (2天)
   - 修改 Ingredient 实体
   - 更新 Repository 接口
   - 编写单元测试

3. **应用层实现** (2天)
   - 实现用例(Create, Update, Delete, ToggleVisibility)
   - 实现查询
   - 编写集成测试

4. **基础设施层** (2天)
   - 实现 Repository
   - 实现 API 端点
   - 添加 JWT 中间件
   - 编写 API 测试

5. **菜谱与库存集成** (1天)
   - 修改 Recipe 实体
   - 修改 User 实体
   - 集成测试

6. **端到端测试** (1天)
   - 完整流程测试
   - 性能测试
   - 安全测试

**总计**: 约 9 天

## 10. 风险与缓解

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| 数据迁移失败 | 数据丢失 | 备份数据库,分步迁移 |
| 权限验证遗漏 | 安全漏洞 | 代码审查,安全测试 |
| 性能下降 | 用户体验差 | 添加索引,查询优化 |
| 现有功能破坏 | 回归问题 | 完整的测试覆盖 |

## 11. 验收标准

- ✅ 用户只能看到自己创建的食材(除非公开)
- ✅ 用户只能修改自己创建的食材
- ✅ 食材可以设置为公开/私有
- ✅ 公开食材对其他用户可见(只读)
- ✅ 菜谱只能使用创建者的食材
- ✅ 库存支持快速创建食材
- ✅ 所有 API 需要认证
- ✅ 测试覆盖率 > 80%
- ✅ 无性能回归

---

**下一步**: 等待用户批准后,将进入实施计划编写阶段。
