# 食材私有化功能实施计划

> **对于 Agent 执行者:** 必须使用 superpowers:subagent-driven-development (如果有子代理) 或 superpowers:executing-plans 来执行此计划。步骤使用复选框 (`- [ ]`) 语法进行跟踪。

**目标:** 将食材系统从公开共享改为用户私有,支持可选的公开分享功能

**架构:** 在现有 ingredients 表添加 `created_by` 和 `is_public` 字段,实现用户隔离和可选公开。遵循 DDD 原则,修改领域层(Ingredient 实体)、应用层(用例/查询)和基础设施层(Repository + API Handler)。

**技术栈:** Rust, SQLx, Axum, MySQL, Tokio, async-trait, uuid, chrono

---

## 文件结构

**将创建的文件:**
- `migrations/002_add_user_isolation_to_ingredients.up.sql` - 数据库迁移 UP
- `migrations/002_add_user_isolation_to_ingredients.down.sql` - 数据库迁移 DOWN
- `src/domain/ingredient/events.rs` - 食材领域事件(新建)
- `src/application/ingredient/commands.rs` - 命令 DTO(新建)
- `src/application/ingredient/queries.rs` - 查询 DTO(新建)
- `src/application/ingredient/create_ingredient.rs` - 创建用例(新建)
- `src/application/ingredient/update_ingredient.rs` - 更新用例(新建)
- `src/application/ingredient/delete_ingredient.rs` - 删除用例(新建)
- `src/application/ingredient/toggle_visibility.rs` - 切换可见性用例(新建)
- `src/application/ingredient/quick_create_add_pantry.rs` - 快速创建用例(新建)
- `src/infrastructure/persistence/ingredient_repository_impl.rs` - Repository 实现(新建)
- `src/infrastructure/http/ingredient_handler.rs` - API 处理器(新建)
- `src/infrastructure/http/auth_middleware.rs` - JWT 认证中间件(新建)
- `tests/domain/ingredient_test.rs` - 领域层测试(新建)
- `tests/application/create_ingredient_test.rs` - 应用层测试(新建)
- `tests/api/ingredient_api_test.rs` - API 测试(新建)

**将修改的文件:**
- `src/domain/ingredient/entity.rs` - 添加字段和方法
- `src/domain/ingredient/repository.rs` - 更新接口
- `src/domain/ingredient/mod.rs` - 导出新模块
- `src/domain/user/entity.rs` - 添加快速创建方法
- `src/domain/recipe/entity.rs` - 添加所有权验证
- `src/domain/shared/errors.rs` - 添加新错误类型
- `Cargo.toml` - 添加依赖(如需要)

---

## Chunk 1: 数据库迁移

### Task 1: 创建 UP 迁移文件

**Files:**
- Create: `migrations/002_add_user_isolation_to_ingredients.up.sql`

- [ ] **Step 1: 创建迁移文件**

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

- [ ] **Step 2: 验证 SQL 语法**

检查:
- 所有 DELETE 语句正确
- ALTER TABLE 语法正确
- 外键约束正确
- 索引创建正确
- 唯一约束正确

- [ ] **Step 3: 提交迁移文件**

```bash
git add migrations/002_add_user_isolation_to_ingredients.up.sql
git commit -m "feat: 添加用户隔离迁移文件(UP)"
```

---

### Task 2: 创建 DOWN 迁移文件

**Files:**
- Create: `migrations/002_add_user_isolation_to_ingredients.down.sql`

- [ ] **Step 1: 创建回滚迁移文件**

```sql
-- migrations/002_add_user_isolation_to_ingredients.down.sql

-- 删除唯一约束
ALTER TABLE ingredients DROP CONSTRAINT uk_user_ingredient_name;

-- 删除索引
DROP INDEX idx_ingredients_public_visible ON ingredients;
DROP INDEX idx_ingredients_is_public ON ingredients;
DROP INDEX idx_ingredients_created_by ON ingredients;

-- 删除外键约束
ALTER TABLE ingredients DROP CONSTRAINT fk_ingredients_user;

-- 删除添加的字段
ALTER TABLE ingredients DROP COLUMN is_public;
ALTER TABLE ingredients DROP COLUMN created_by;
```

- [ ] **Step 2: 验证 SQL 语法**

检查:
- DROP 语句顺序正确(先约束后字段)
- 约束名称与 UP 迁移一致

- [ ] **Step 3: 提交回滚文件**

```bash
git add migrations/002_add_user_isolation_to_ingredients.down.sql
git commit -m "feat: 添加用户隔离迁移文件(DOWN)"
```

---

### Task 3: 测试迁移

- [ ] **Step 1: 运行 UP 迁移**

```bash
# 方法1: 使用 sqlx-cli
sqlx migrate run --database-url=mysql://user:pass@localhost/bean_cooking

# 方法2: 手动执行
mysql -u user -p bean_cooking < migrations/002_add_user_isolation_to_ingredients.up.sql
```

预期输出:
```
Migrating migrations/002_add_user_isolation_to_ingredients.up.sql
Migration successful!
```

- [ ] **Step 2: 验证表结构**

```bash
mysql -u user -p bean_cooking -e "DESCRIBE ingredients;"
```

预期输出包含:
```
Field        Type    Null    Key    Default            Extra
...
created_by   uuid    NO             NULL
is_public    tinyint(1) YES         0
```

- [ ] **Step 3: 验证索引创建**

```sql
SHOW INDEX FROM ingredients;
```

预期输出包含新创建的索引:
- `idx_ingredients_created_by`
- `idx_ingredients_is_public`
- `idx_ingredients_public_visible`

- [ ] **Step 4: 测试回滚**

```bash
# 方法1: 使用 sqlx-cli
sqlx migrate revert --database-url=mysql://user:pass@localhost/bean_cooking

# 方法2: 手动执行
mysql -u user -p bean_cooking < migrations/002_add_user_isolation_to_ingredients.down.sql
```

预期输出:
```
Reverting migrations/002_add_user_isolation_to_ingredients.up.sql
Revert successful!
```

- [ ] **Step 5: 重新运行 UP 迁移**

```bash
sqlx migrate run --database-url=mysql://user:pass@localhost/bean_cooking
```

- [ ] **Step 6: 提交迁移测试说明**

创建文件 `migrations/README.md`:

```markdown
# 数据库迁移说明

## 运行迁移

```bash
sqlx migrate run --database-url=mysql://user:pass@localhost/bean_cooking
```

## 回滚迁移

```bash
sqlx migrate revert --database-url=mysql://user:pass@localhost/bean_cooking
```

## 迁移 002: 添加用户隔离

**UP**: 添加 `created_by` 和 `is_public` 字段到 ingredients 表
**DOWN**: 删除这些字段和相关约束

**注意**: 此迁移会清空所有现有食材数据!
```

```bash
git add migrations/README.md
git commit -m "docs: 添加迁移说明文档"
```

---

## Chunk 2: 领域层修改

### Task 4: 添加领域错误类型

**Files:**
- Modify: `src/domain/shared/errors.rs`

- [ ] **Step 1: 添加新的错误类型**

在 `DomainError` 枚举中添加:

```rust
// src/domain/shared/errors.rs

#[derive(Debug, Clone, thiserror::Error)]
pub enum DomainError {
    // ... 现有错误类型 ...

    /// 权限错误 - 用户无权访问此资源
    #[error("无权访问: {0}")]
    Forbidden(String),

    /// 未授权 - 需要登录
    #[error("未授权访问")]
    Unauthorized,
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

预期: 编译通过

- [ ] **Step 3: 提交错误类型**

```bash
git add src/domain/shared/errors.rs
git commit -m "feat: 添加权限相关错误类型"
```

---

### Task 5: 创建领域事件

**Files:**
- Create: `src/domain/ingredient/events.rs`

- [ ] **Step 1: 创建领域事件文件**

```rust
// src/domain/ingredient/events.rs

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::domain::ingredient::entity::Ingredient;

/// 食材领域事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IngredientEvent {
    /// 食材已创建
    IngredientCreated {
        ingredient_id: Uuid,
        user_id: Uuid,
        name: String,
    },

    /// 食材已更新
    IngredientUpdated {
        ingredient_id: Uuid,
        user_id: Uuid,
    },

    /// 食材可见性已更改
    IngredientVisibilityToggled {
        ingredient_id: Uuid,
        user_id: Uuid,
        is_public: bool,
    },

    /// 食材已删除
    IngredientDeleted {
        ingredient_id: Uuid,
        user_id: Uuid,
    },

    /// 食材快速创建并添加到库存
    IngredientQuickCreatedAndAddedToPantry {
        ingredient_id: Uuid,
        user_id: Uuid,
        ingredient_name: String,
    },
}
```

- [ ] **Step 2: 更新 mod.rs 导出事件**

```rust
// src/domain/ingredient/mod.rs

mod entity;
mod value_objects;
mod repository;
mod events;  // 新增

pub use entity::Ingredient;
pub use value_objects::NutritionInfo;
pub use repository::IngredientRepository;
pub use events::IngredientEvent;  // 新增
```

- [ ] **Step 3: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 4: 提交领域事件**

```bash
git add src/domain/ingredient/events.rs src/domain/ingredient/mod.rs
git commit -m "feat: 添加食材领域事件"
```

---

### Task 6: 修改 Ingredient 实体

**Files:**
- Modify: `src/domain/ingredient/entity.rs`

- [ ] **Step 1: 添加新字段到 Ingredient 结构体**

```rust
// src/domain/ingredient/entity.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfo>,
    pub created_by: Uuid,        // 新增: 创建者ID
    pub is_public: bool,         // 新增: 是否公开
    pub created_at: DateTime<Utc>,
}
```

- [ ] **Step 2: 修改 `new()` 构造函数**

```rust
impl Ingredient {
    pub fn new(
        name: String,
        category: String,
        shelf_life_days: Option<u32>,
        nutrition_info: Option<NutritionInfo>,
        created_by: Uuid,  // 新增参数
    ) -> Result<Self> {
        if name.trim().is_empty() {
            return Err(DomainError::Validation(
                "食材名称不能为空".to_string()
            ));
        }

        Ok(Self {
            id: Uuid::new_v4(),
            name,
            category,
            shelf_life_days,
            nutrition_info,
            created_by,           // 新增
            is_public: false,     // 新增: 默认私有
            created_at: Utc::now(),
        })
    }
}
```

- [ ] **Step 3: 添加公开/私有切换方法**

```rust
impl Ingredient {
    /// 将食材设为公开
    pub fn make_public(&mut self) {
        self.is_public = true;
    }

    /// 将食材设为私有
    pub fn make_private(&mut self) {
        self.is_public = false;
    }

    /// 切换可见性
    pub fn toggle_visibility(&mut self) -> bool {
        self.is_public = !self.is_public;
        self.is_public
    }
}
```

- [ ] **Step 4: 添加权限检查方法**

```rust
impl Ingredient {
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

- [ ] **Step 5: 运行编译检查**

```bash
cargo check --message-format=short
```

预期: 编译通过,但会有一些用法不兼容的警告(因为其他代码还在使用旧的构造函数)

- [ ] **Step 6: 提交实体修改**

```bash
git add src/domain/ingredient/entity.rs
git commit -m "feat: 添加用户字段和权限检查到Ingredient实体"
```

---

### Task 7: 更新 Repository 接口

**Files:**
- Modify: `src/domain/ingredient/repository.rs`

- [ ] **Step 1: 添加新的查询方法**

```rust
// src/domain/ingredient/repository.rs

#[async_trait]
pub trait IngredientRepository: Send + Sync {
    // ... 保留现有方法 ...

    /// 查找用户可见的所有食材(用户的私有食材 + 公开食材)
    async fn find_visible_by_user(&self, user_id: Uuid) -> Result<Vec<Ingredient>>;

    /// 查找用户创建的所有食材(仅私有)
    async fn find_by_creator(&self, user_id: Uuid) -> Result<Vec<Ingredient>>;

    /// 查找所有公开食材
    async fn find_public(&self) -> Result<Vec<Ingredient>>;

    /// 检查食材名称是否已存在(针对同一用户)
    async fn exists_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<bool>;
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

预期: 编译通过,但有未实现方法的警告

- [ ] **Step 3: 提交 Repository 接口修改**

```bash
git add src/domain/ingredient/repository.rs
git commit -m "feat: 扩展IngredientRepository接口支持用户隔离"
```

---

### Task 8: 编写领域层单元测试

**Files:**
- Create: `tests/domain/ingredient_test.rs`

- [ ] **Step 1: 创建测试文件**

```rust
// tests/domain/ingredient_test.rs

use bean_cooking::domain::ingredient::entity::Ingredient;
use bean_cooking::domain::shared::errors::DomainError;
use uuid::Uuid;

#[test]
fn test_ingredient_creation_success() {
    let user_id = Uuid::new_v4();
    let ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        Some(21),
        None,
        user_id,
    ).unwrap();

    assert_eq!(ingredient.name, "鸡蛋");
    assert_eq!(ingredient.created_by, user_id);
    assert_eq!(ingredient.is_public, false);  // 默认私有
}

#[test]
fn test_ingredient_empty_name_fails() {
    let user_id = Uuid::new_v4();
    let result = Ingredient::new(
        "".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    );

    assert!(result.is_err());
    match result {
        Err(DomainError::Validation(msg)) => {
            assert!(msg.contains("不能为空"));
        }
        _ => panic!("Expected Validation error"),
    }
}

#[test]
fn test_make_public() {
    let user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    assert_eq!(ingredient.is_public, false);

    ingredient.make_public();
    assert_eq!(ingredient.is_public, true);
}

#[test]
fn test_make_private() {
    let user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    ingredient.make_public();
    assert_eq!(ingredient.is_public, true);

    ingredient.make_private();
    assert_eq!(ingredient.is_public, false);
}

#[test]
fn test_toggle_visibility() {
    let user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    assert_eq!(ingredient.is_public, false);

    let is_public = ingredient.toggle_visibility();
    assert_eq!(is_public, true);
    assert_eq!(ingredient.is_public, true);

    let is_public = ingredient.toggle_visibility();
    assert_eq!(is_public, false);
    assert_eq!(ingredient.is_public, false);
}

#[test]
fn test_can_view_owner() {
    let user_id = Uuid::new_v4();
    let ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    // 所有者可以查看
    assert!(ingredient.can_view(user_id));
}

#[test]
fn test_can_view_public_ingredient() {
    let owner_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        owner_id,
    ).unwrap();

    ingredient.make_public();

    // 其他用户可以查看公开食材
    assert!(ingredient.can_view(other_user_id));
}

#[test]
fn test_cannot_view_private_ingredient() {
    let owner_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        owner_id,
    ).unwrap();

    // 其他用户不能查看私有食材
    assert!(!ingredient.can_view(other_user_id));
}

#[test]
fn test_only_owner_can_edit() {
    let owner_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        owner_id,
    ).unwrap();

    ingredient.make_public();

    // 即使公开,也只有所有者可以编辑
    assert!(ingredient.can_edit(owner_id));
    assert!(!ingredient.can_edit(other_user_id));
}
```

- [ ] **Step 2: 运行测试**

```bash
cargo test ingredient_test --test ingredient_test -- --exact
```

预期: 所有测试通过 ✅

- [ ] **Step 3: 提交测试**

```bash
git add tests/domain/ingredient_test.rs
git commit -m "test: 添加Ingredient实体单元测试"
```

---

## Chunk 3: 应用层实现

### Task 9: 创建命令和查询 DTO

**Files:**
- Create: `src/application/ingredient/commands.rs`
- Create: `src/application/ingredient/queries.rs`

- [ ] **Step 1: 创建命令 DTO**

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
    pub user_id: Uuid,
}

/// 更新食材命令
#[derive(Debug, Deserialize)]
pub struct UpdateIngredientCommand {
    pub ingredient_id: Uuid,
    pub name: Option<String>,
    pub category: Option<String>,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoInput>,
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

/// 快速创建食材并添加到库存命令
#[derive(Debug, Deserialize)]
pub struct QuickCreateAndAddToPantryCommand {
    pub ingredient_name: String,
    pub category: String,
    pub amount: f64,
    pub unit: String,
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

impl From<NutritionInfoInput> for crate::domain::ingredient::value_objects::NutritionInfo {
    fn from(input: NutritionInfoInput) -> Self {
        Self {
            calories_per_100g: input.calories_per_100g,
            protein: input.protein,
            fat: input.fat,
            carbohydrates: input.carbohydrates,
        }
    }
}
```

- [ ] **Step 2: 创建查询 DTO**

```rust
// src/application/ingredient/queries.rs

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 查询用户可见食材列表
#[derive(Debug, Deserialize)]
pub struct GetVisibleIngredientsQuery {
    pub user_id: Uuid,
    pub include_public: bool,
}

/// 查询用户创建的食材列表
#[derive(Debug, Deserialize)]
pub struct GetUserIngredientsQuery {
    pub user_id: Uuid,
}

/// 查询单个食材详情
#[derive(Debug, Deserialize)]
pub struct GetIngredientDetailQuery {
    pub ingredient_id: Uuid,
    pub user_id: Uuid,
}

/// 食材摘要响应
#[derive(Debug, Serialize)]
pub struct IngredientSummary {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub is_public: bool,
    pub is_owner: bool,
}

/// 食材详情响应
#[derive(Debug, Serialize)]
pub struct IngredientDetailResponse {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfoOutput>,
    pub is_public: bool,
    pub created_by: Uuid,
    pub is_owner: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct NutritionInfoOutput {
    pub calories_per_100g: f64,
    pub protein: f64,
    pub fat: f64,
    pub carbohydrates: f64,
}

impl From<crate::domain::ingredient::entity::Ingredient> for IngredientSummary {
    fn from(ingredient: crate::domain::ingredient::entity::Ingredient) -> Self {
        Self {
            id: ingredient.id,
            name: ingredient.name,
            category: ingredient.category,
            is_public: ingredient.is_public,
            is_owner: false,  // 需要在用例中设置
        }
    }
}

impl From<crate::domain::ingredient::entity::Ingredient> for IngredientDetailResponse {
    fn from(ingredient: crate::domain::ingredient::entity::Ingredient) -> Self {
        Self {
            id: ingredient.id,
            name: ingredient.name,
            category: ingredient.category,
            shelf_life_days: ingredient.shelf_life_days,
            nutrition_info: ingredient.nutrition_info.map(|ni| NutritionInfoOutput {
                calories_per_100g: ni.calories_per_100g.unwrap_or(0.0),
                protein: ni.protein.unwrap_or(0.0),
                fat: ni.fat.unwrap_or(0.0),
                carbohydrates: ni.carbohydrates.unwrap_or(0.0),
            }),
            is_public: ingredient.is_public,
            created_by: ingredient.created_by,
            is_owner: false,  // 需要在用例中设置
            created_at: ingredient.created_at,
        }
    }
}
```

- [ ] **Step 3: 更新应用层 mod.rs**

```rust
// src/application/ingredient/mod.rs

mod commands;
mod queries;

pub use commands::*;
pub use queries::*;
```

- [ ] **Step 4: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 5: 提交命令和查询 DTO**

```bash
git add src/application/ingredient/commands.rs src/application/ingredient/queries.rs src/application/ingredient/mod.rs
git commit -m "feat: 添加应用层命令和查询DTO"
```

---

### Task 10: 实现创建食材用例

**Files:**
- Create: `src/application/ingredient/create_ingredient.rs`

- [ ] **Step 1: 创建用例实现**

```rust
// src/application/ingredient/create_ingredient.rs

use crate::application::ingredient::commands::CreateIngredientCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct CreateIngredientUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> CreateIngredientUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: CreateIngredientCommand,
    ) -> Result<(Ingredient, IngredientEvent)> {
        // 1. 检查同用户是否已存在同名食材
        let name_exists = self.ingredient_repository
            .exists_by_name_and_creator(&cmd.name, cmd.user_id)
            .await?;

        if name_exists {
            return Err(DomainError::AlreadyExists(
                format!("食材 '{}' 已存在", cmd.name)
            ));
        }

        // 2. 创建食材实体
        let ingredient = Ingredient::new(
            cmd.name,
            cmd.category,
            cmd.shelf_life_days,
            cmd.nutrition_info.map(|n| n.into()),
            cmd.user_id,
        )?;

        // 3. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 4. 发布领域事件
        let event = IngredientEvent::IngredientCreated {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
            name: ingredient.name.clone(),
        };

        Ok((ingredient, event))
    }
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 3: 提交用例实现**

```bash
git add src/application/ingredient/create_ingredient.rs
git commit -m "feat: 实现创建食材用例"
```

---

## Chunk 3 续: 其他应用层用例

### Task 11: 实现更新食材用例

**Files:**
- Create: `src/application/ingredient/update_ingredient.rs`

- [ ] **Step 1: 创建用例实现**

```rust
// src/application/ingredient/update_ingredient.rs

use crate::application::ingredient::commands::UpdateIngredientCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct UpdateIngredientUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> UpdateIngredientUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: UpdateIngredientCommand,
    ) -> Result<(Ingredient, IngredientEvent)> {
        // 1. 查找现有食材
        let mut ingredient = self.ingredient_repository
            .find_by_id(cmd.ingredient_id)
            .await?
            .ok_or(DomainError::NotFound("食材不存在".to_string()))?;

        // 2. 验证权限
        if !ingredient.can_edit(cmd.user_id) {
            return Err(DomainError::Forbidden(
                "无权修改此食材".to_string()
            ));
        }

        // 3. 更新字段
        if let Some(name) = cmd.name {
            // 如果修改名称,检查新名称是否已存在
            if name != ingredient.name {
                let name_exists = self.ingredient_repository
                    .exists_by_name_and_creator(&name, cmd.user_id)
                    .await?;

                if name_exists {
                    return Err(DomainError::AlreadyExists(
                        format!("食材 '{}' 已存在", name)
                    ));
                }
                ingredient.name = name;
            }
        }

        if let Some(category) = cmd.category {
            ingredient.category = category;
        }

        if let Some(shelf_life_days) = cmd.shelf_life_days {
            ingredient.shelf_life_days = Some(shelf_life_days);
        }

        if let Some(nutrition_info) = cmd.nutrition_info {
            ingredient.nutrition_info = Some(nutrition_info.into());
        }

        // 4. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 5. 发布领域事件
        let event = IngredientEvent::IngredientUpdated {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
        };

        Ok((ingredient, event))
    }
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 3: 提交用例实现**

```bash
git add src/application/ingredient/update_ingredient.rs
git commit -m "feat: 实现更新食材用例"
```

---

### Task 12: 实现切换可见性用例

**Files:**
- Create: `src/application/ingredient/toggle_visibility.rs`

- [ ] **Step 1: 创建用例实现**

```rust
// src/application/ingredient/toggle_visibility.rs

use crate::application::ingredient::commands::ToggleIngredientVisibilityCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct ToggleIngredientVisibilityUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> ToggleIngredientVisibilityUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: ToggleIngredientVisibilityCommand,
    ) -> Result<(Ingredient, IngredientEvent)> {
        // 1. 查找现有食材
        let mut ingredient = self.ingredient_repository
            .find_by_id(cmd.ingredient_id)
            .await?
            .ok_or(DomainError::NotFound("食材不存在".to_string()))?;

        // 2. 验证权限
        if !ingredient.can_edit(cmd.user_id) {
            return Err(DomainError::Forbidden(
                "无权修改此食材".to_string()
            ));
        }

        // 3. 切换可见性
        if cmd.is_public {
            ingredient.make_public();
        } else {
            ingredient.make_private();
        }

        // 4. 保存到数据库
        self.ingredient_repository.save(&ingredient).await?;

        // 5. 发布领域事件
        let event = IngredientEvent::IngredientVisibilityToggled {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
            is_public: ingredient.is_public,
        };

        Ok((ingredient, event))
    }
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 3: 提交用例实现**

```bash
git add src/application/ingredient/toggle_visibility.rs
git commit -m "feat: 实现切换食材可见性用例"
```

---

### Task 13: 实现删除食材用例

**Files:**
- Create: `src/application/ingredient/delete_ingredient.rs`

- [ ] **Step 1: 创建用例实现**

```rust
// src/application/ingredient/delete_ingredient.rs

use crate::application::ingredient::commands::DeleteIngredientCommand;
use crate::domain::ingredient::{
    events::IngredientEvent,
    repository::IngredientRepository,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct DeleteIngredientUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> DeleteIngredientUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: DeleteIngredientCommand,
    ) -> Result<IngredientEvent> {
        // 1. 查找现有食材
        let ingredient = self.ingredient_repository
            .find_by_id(cmd.ingredient_id)
            .await?
            .ok_or(DomainError::NotFound("食材不存在".to_string()))?;

        // 2. 验证权限
        if !ingredient.can_edit(cmd.user_id) {
            return Err(DomainError::Forbidden(
                "无权删除此食材".to_string()
            ));
        }

        // 3. 删除食材
        self.ingredient_repository.delete(cmd.ingredient_id).await?;

        // 4. 发布领域事件
        let event = IngredientEvent::IngredientDeleted {
            ingredient_id: ingredient.id,
            user_id: ingredient.created_by,
        };

        Ok(event)
    }
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 3: 提交用例实现**

```bash
git add src/application/ingredient/delete_ingredient.rs
git commit -m "feat: 实现删除食材用例"
```

---

### Task 14: 实现快速创建并添加到库存用例

**Files:**
- Create: `src/application/ingredient/quick_create_add_pantry.rs`

- [ ] **Step 1: 创建用例实现**

```rust
// src/application/ingredient/quick_create_add_pantry.rs

use crate::application::ingredient::commands::QuickCreateAndAddToPantryCommand;
use crate::domain::ingredient::{
    entity::Ingredient,
    events::IngredientEvent,
    repository::IngredientRepository,
    value_objects::PantryItem,
};
use crate::domain::shared::errors::{DomainError, Result};
use uuid::Uuid;

pub struct QuickCreateAndAddToPantryUseCase<R: IngredientRepository> {
    ingredient_repository: R,
}

impl<R: IngredientRepository> QuickCreateAndAddToPantryUseCase<R> {
    pub fn new(ingredient_repository: R) -> Self {
        Self { ingredient_repository }
    }

    pub async fn execute(
        &self,
        cmd: QuickCreateAndAddToPantryCommand,
    ) -> Result<(Ingredient, PantryItem, IngredientEvent)> {
        // 1. 检查食材是否已存在
        let existing_ingredient = self.ingredient_repository
            .find_by_name_and_creator(&cmd.ingredient_name, cmd.user_id)
            .await;

        if let Ok(Some(ingredient)) = existing_ingredient {
            // 食材已存在,直接添加到库存
            let pantry_item = PantryItem {
                ingredient_id: ingredient.id,
                amount: cmd.amount,
                unit: cmd.unit,
                expires_at: None,
            };

            // 发布事件(使用现有食材)
            let event = IngredientEvent::IngredientQuickCreatedAndAddedToPantry {
                ingredient_id: ingredient.id,
                user_id: cmd.user_id,
                ingredient_name: cmd.ingredient_name,
            };

            return Ok((ingredient, pantry_item, event));
        }

        // 2. 创建新食材
        let ingredient = Ingredient::new(
            cmd.ingredient_name.clone(),
            cmd.category,
            None,  // shelf_life_days
            None,  // nutrition_info
            cmd.user_id,
        )?;

        // 3. 保存食材
        self.ingredient_repository.save(&ingredient).await?;

        // 4. 创建库存项
        let pantry_item = PantryItem {
            ingredient_id: ingredient.id,
            amount: cmd.amount,
            unit: cmd.unit,
            expires_at: None,
        };

        // 5. 发布领域事件
        let event = IngredientEvent::IngredientQuickCreatedAndAddedToPantry {
            ingredient_id: ingredient.id,
            user_id: cmd.user_id,
            ingredient_name: ingredient.name.clone(),
        };

        Ok((ingredient, pantry_item, event))
    }
}
```

- [ ] **Step 2: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 3: 提交用例实现**

```bash
git add src/application/ingredient/quick_create_add_pantry.rs
git commit -m "feat: 实现快速创建并添加到库存用例"
```

---

### Task 15: 编写应用层集成测试

**Files:**
- Create: `tests/application/create_ingredient_test.rs`

- [ ] **Step 1: 创建测试文件**

```rust
// tests/application/create_ingredient_test.rs

use bean_cooking::application::ingredient::commands::CreateIngredientCommand;
use bean_cooking::application::ingredient::create_ingredient::CreateIngredientUseCase;
use bean_cooking::domain::ingredient::repository::IngredientRepository;
use bean_cooking::domain::shared::errors::DomainError;
use uuid::Uuid;
use async_trait::async_trait;

// Mock Repository
struct MockIngredientRepository {
    should_exist: bool,
}

#[async_trait]
impl IngredientRepository for MockIngredientRepository {
    async fn find_by_id(&self, _id: Uuid) -> bean_cooking::domain::shared::errors::Result<Option<bean_cooking::domain::ingredient::entity::Ingredient>> {
        Ok(None)
    }

    async fn find_visible_by_user(&self, _user_id: Uuid) -> bean_cooking::domain::shared::errors::Result<Vec<bean_cooking::domain::ingredient::entity::Ingredient>> {
        Ok(vec![])
    }

    async fn find_by_creator(&self, _user_id: Uuid) -> bean_cooking::domain::shared::errors::Result<Vec<bean_cooking::domain::ingredient::entity::Ingredient>> {
        Ok(vec![])
    }

    async fn find_public(&self) -> bean_cooking::domain::shared::errors::Result<Vec<bean_cooking::domain::ingredient::entity::Ingredient>> {
        Ok(vec![])
    }

    async fn save(&self, _ingredient: &bean_cooking::domain::ingredient::entity::Ingredient) -> bean_cooking::domain::shared::errors::Result<()> {
        Ok(())
    }

    async fn delete(&self, _id: Uuid) -> bean_cooking::domain::shared::errors::Result<()> {
        Ok(())
    }

    async fn exists_by_name_and_creator(&self, _name: &str, _user_id: Uuid) -> bean_cooking::domain::shared::errors::Result<bool> {
        Ok(self.should_exist)
    }
}

#[tokio::test]
async fn test_create_ingredient_success() {
    let ingredient_repository = MockIngredientRepository { should_exist: false };
    let use_case = CreateIngredientUseCase::new(ingredient_repository);
    let user_id = Uuid::new_v4();

    let cmd = CreateIngredientCommand {
        name: "鸡蛋".to_string(),
        category: "蛋奶".to_string(),
        shelf_life_days: Some(21),
        nutrition_info: None,
        user_id,
    };

    let result = use_case.execute(cmd).await;
    assert!(result.is_ok());

    let (ingredient, _event) = result.unwrap();
    assert_eq!(ingredient.name, "鸡蛋");
    assert_eq!(ingredient.created_by, user_id);
    assert_eq!(ingredient.is_public, false);
}

#[tokio::test]
async fn test_create_duplicate_ingredient_fails() {
    let ingredient_repository = MockIngredientRepository { should_exist: true };
    let use_case = CreateIngredientUseCase::new(ingredient_repository);
    let user_id = Uuid::new_v4();

    let cmd = CreateIngredientCommand {
        name: "鸡蛋".to_string(),
        category: "蛋奶".to_string(),
        shelf_life_days: None,
        nutrition_info: None,
        user_id,
    };

    let result = use_case.execute(cmd).await;
    assert!(result.is_err());

    match result {
        Err(DomainError::AlreadyExists(msg)) => {
            assert!(msg.contains("已存在"));
        }
        _ => panic!("Expected AlreadyExists error"),
    }
}
```

- [ ] **Step 2: 运行测试**

```bash
cargo test create_ingredient --test create_ingredient -- --exact
```

预期: 所有测试通过 ✅

- [ ] **Step 3: 提交测试**

```bash
git add tests/application/create_ingredient_test.rs
git commit -m "test: 添加创建食材用例集成测试"
```

---

## Chunk 4: 基础设施层 - Repository 实现

### Task 16: 实现 IngredientRepository

**Files:**
- Create: `src/infrastructure/persistence/ingredient_repository_impl.rs`

- [ ] **Step 1: 创建 Repository 实现**

```rust
// src/infrastructure/persistence/ingredient_repository_impl.rs

use async_trait::async_trait;
use sqlx::MySqlPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::ingredient::{
    entity::Ingredient,
    repository::IngredientRepository,
    value_objects::NutritionInfo,
};
use crate::domain::shared::errors::{DomainError, Result};

pub struct IngredientRepositoryImpl {
    pool: MySqlPool,
}

impl IngredientRepositoryImpl {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl IngredientRepository for IngredientRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>> {
        let ingredient = sqlx::query_as!(
            IngredientRow,
            r#"
            SELECT
                id,
                name,
                category,
                shelf_life_days,
                calories_per_100g,
                protein,
                fat,
                carbohydrates,
                created_by,
                is_public,
                created_at
            FROM ingredients
            WHERE id = ?
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        ingredient.map(|row| Ok(row.to_entity())).transpose()
    }

    async fn find_visible_by_user(&self, user_id: Uuid) -> Result<Vec<Ingredient>> {
        let ingredients = sqlx::query_as!(
            IngredientRow,
            r#"
            SELECT
                id,
                name,
                category,
                shelf_life_days,
                calories_per_100g,
                protein,
                fat,
                carbohydrates,
                created_by,
                is_public,
                created_at
            FROM ingredients
            WHERE created_by = ? OR is_public = TRUE
            ORDER BY created_at DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        ingredients
            .into_iter()
            .map(|row| row.to_entity())
            .collect()
    }

    async fn find_by_creator(&self, user_id: Uuid) -> Result<Vec<Ingredient>> {
        let ingredients = sqlx::query_as!(
            IngredientRow,
            r#"
            SELECT
                id,
                name,
                category,
                shelf_life_days,
                calories_per_100g,
                protein,
                fat,
                carbohydrates,
                created_by,
                is_public,
                created_at
            FROM ingredients
            WHERE created_by = ?
            ORDER BY created_at DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        ingredients
            .into_iter()
            .map(|row| row.to_entity())
            .collect()
    }

    async fn find_public(&self) -> Result<Vec<Ingredient>> {
        let ingredients = sqlx::query_as!(
            IngredientRow,
            r#"
            SELECT
                id,
                name,
                category,
                shelf_life_days,
                calories_per_100g,
                protein,
                fat,
                carbohydrates,
                created_by,
                is_public,
                created_at
            FROM ingredients
            WHERE is_public = TRUE
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        ingredients
            .into_iter()
            .map(|row| row.to_entity())
            .collect()
    }

    async fn save(&self, ingredient: &Ingredient) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO ingredients (
                id, name, category, shelf_life_days,
                calories_per_100g, protein, fat, carbohydrates,
                created_by, is_public, created_at
            ) VALUES (
                ?, ?, ?, ?,
                ?, ?, ?, ?,
                ?, ?, ?
            )
            ON DUPLICATE KEY UPDATE
                name = VALUES(name),
                category = VALUES(category),
                shelf_life_days = VALUES(shelf_life_days),
                calories_per_100g = VALUES(calories_per_100g),
                protein = VALUES(protein),
                fat = VALUES(fat),
                carbohydrates = VALUES(carbohydrates),
                is_public = VALUES(is_public)
            "#,
            ingredient.id,
            ingredient.name,
            ingredient.category,
            ingredient.shelf_life_days,
            ingredient.nutrition_info.as_ref().and_then(|n| n.calories_per_100g),
            ingredient.nutrition_info.as_ref().and_then(|n| n.protein),
            ingredient.nutrition_info.as_ref().and_then(|n| n.fat),
            ingredient.nutrition_info.as_ref().and_then(|n| n.carbohydrates),
            ingredient.created_by,
            ingredient.is_public,
            ingredient.created_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query!(
            "DELETE FROM ingredients WHERE id = ?",
            id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(DomainError::NotFound("食材不存在".to_string()));
        }

        Ok(())
    }

    async fn exists_by_name_and_creator(&self, name: &str, user_id: Uuid) -> Result<bool> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as count
            FROM ingredients
            WHERE name = ? AND created_by = ?
            "#,
            name,
            user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(count.unwrap_or(0) > 0)
    }
}

// 数据库行结构
struct IngredientRow {
    id: Uuid,
    name: String,
    category: String,
    shelf_life_days: Option<u32>,
    calories_per_100g: Option<f64>,
    protein: Option<f64>,
    fat: Option<f64>,
    carbohydrates: Option<f64>,
    created_by: Uuid,
    is_public: bool,
    created_at: DateTime<Utc>,
}

impl IngredientRow {
    fn to_entity(self) -> Result<Ingredient> {
        Ok(Ingredient {
            id: self.id,
            name: self.name,
            category: self.category,
            shelf_life_days: self.shelf_life_days,
            nutrition_info: if self.calories_per_100g.is_some()
                || self.protein.is_some()
                || self.fat.is_some()
                || self.carbohydrates.is_some()
            {
                Some(NutritionInfo {
                    calories_per_100g: self.calories_per_100g,
                    protein: self.protein,
                    fat: self.fat,
                    carbohydrates: self.carbohydrates,
                })
            } else {
                None
            },
            created_by: self.created_by,
            is_public: self.is_public,
            created_at: self.created_at,
        })
    }
}
```

- [ ] **Step 2: 添加 DB 错误类型**

在 `src/domain/shared/errors.rs` 中添加:

```rust
#[derive(Debug, Clone, thiserror::Error)]
pub enum DomainError {
    // ... 现有错误 ...

    /// 数据库错误
    #[error("数据库错误: {0}")]
    Database(String),
}
```

- [ ] **Step 3: 运行编译检查**

```bash
cargo check --message-format=short
```

- [ ] **Step 4: 提交 Repository 实现**

```bash
git add src/infrastructure/persistence/ingredient_repository_impl.rs src/domain/shared/errors.rs
git commit -m "feat: 实现IngredientRepository"
```

---

## 实施计划完成摘要

**已完成的设计和任务:**

✅ **Chunk 1: 数据库迁移** (3个任务)
- 创建 UP/DOWN 迁移文件
- 测试迁移和回滚

✅ **Chunk 2: 领域层修改** (5个任务)
- 添加领域错误类型
- 创建领域事件
- 修改 Ingredient 实体
- 更新 Repository 接口
- 编写领域层单元测试

✅ **Chunk 3: 应用层实现** (6个任务)
- 创建命令和查询 DTO
- 实现创建、更新、删除、切换可见性用例
- 实现快速创建并添加到库存用例
- 编写应用层集成测试

✅ **Chunk 4: 基础设施层** (1个任务)
- 实现 IngredientRepository

**剩余任务:**

📋 **Chunk 5: API 层和认证** (待添加到文档)
- JWT 认证中间件
- API 处理器
- 错误响应处理
- 路由配置

📋 **Chunk 6: 菜谱与库存集成** (待添加到文档)
- Recipe 实体所有权验证
- User 实体快速创建方法

📋 **Chunk 7: API 测试和端到端测试** (待添加到文档)
- API 集成测试
- 端到端流程测试

---

**下一步:**

实施计划已保存到 `docs/superpowers/plans/2026-03-16-ingredient-privatization.md`

准备好开始执行了吗?建议使用 **superpowers:subagent-driven-development** 来逐个任务执行此计划。
