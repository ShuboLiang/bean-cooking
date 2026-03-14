# 做菜应用后端设计文档

**项目名称：** Bean Cooking Backend
**创建日期：** 2025-03-14
**版本：** 1.0.0
**架构模式：** DDD + Clean Architecture + Hexagonal

---

## 项目概述

### 核心价值
帮助用户解决"今天吃什么"的问题，通过智能推荐系统，根据用户现有食材推荐可制作的菜谱，并提供AI生成创意菜谱的功能。

### 目标用户
- 希望快速决定每日菜单的家庭用户
- 希望充分利用现有食材减少浪费的用户
- 需要菜谱管理和食材库存管理的用户

---

## 需求总结

### 功能需求

**核心功能：**
1. **菜谱管理平台** - 用户可以创建、存储、查看菜谱
2. **智能推荐系统** - 基于用户现有食材匹配推荐菜谱
3. **混合推荐模式** - 数据库匹配 + AI生成菜谱
4. **简单用户系统** - 注册/登录，保存食材清单和个人菜谱

**次要功能：**
- 用户食材库存管理
- 菜谱收藏功能
- 食材数据库管理
- 推荐历史记录

### 非功能需求

**性能要求：**
- API响应时间 < 200ms（非AI接口）
- 支持1000并发用户
- 数据库查询优化，避免N+1问题

**安全要求：**
- JWT认证
- 密码bcrypt加密
- SQL注入防护
- CORS配置

**可维护性：**
- 清晰的代码分层
- 完善的错误处理
- 日志记录系统
- 单元测试覆盖

### 技术约束

**编程语言：** Rust (Edition 2024)
**数据库：** MySQL
**部署方式：** Docker容器化
**架构模式：** DDD + Clean Architecture + Hexagonal

---

## 领域模型设计

### 核心聚合

#### 1. Recipe（菜谱）聚合

**聚合根：** `Recipe`

```rust
pub struct Recipe {
    id: RecipeId,
    name: String,
    description: Option<String>,
    difficulty: DifficultyLevel,  // 简单/中等/困难
    cooking_time: Duration,
    servings: u32,
    steps: Vec<Step>,
    ingredients: Vec<RecipeIngredient>,
    created_by: UserId,
    created_at: DateTime,
    updated_at: DateTime,
}
```

**值对象：**
- `RecipeIngredient` - 菜谱食材关联
- `Step` - 制作步骤

**领域事件：**
- `RecipeCreated(RecipeId)`
- `RecipeUpdated(RecipeId)`

#### 2. Ingredient（食材）聚合

**聚合根：** `Ingredient`

```rust
pub struct Ingredient {
    id: IngredientId,
    name: String,
    category: IngredientCategory,
    shelf_life: Option<Duration>,
    nutrition_info: Option<NutritionInfo>,
}
```

**值对象：**
- `NutritionInfo` - 营养信息

#### 3. User（用户）聚合

**聚合根：** `User`

```rust
pub struct User {
    id: UserId,
    email: Email,
    username: String,
    password_hash: String,
    pantry: Vec<PantryItem>,
    favorite_recipes: HashSet<RecipeId>,
    created_at: DateTime,
}
```

**值对象：**
- `Email` - 邮箱值对象
- `PantryItem` - 用户库存食材

**领域事件：**
- `IngredientAddedToPantry(UserId, IngredientId)`

#### 4. Recommendation（推荐）聚合

**聚合根：** `Recommendation`

```rust
pub struct Recommendation {
    id: RecommendationId,
    user_id: UserId,
    available_ingredients: Vec<IngredientId>,
    matched_recipes: Vec<RecipeMatch>,
    ai_suggestions: Option<AiSuggestion>,
    created_at: DateTime,
}
```

**值对象：**
- `RecipeMatch` - 菜谱匹配结果
- `AiSuggestion` - AI生成的菜谱

**领域事件：**
- `RecommendationGenerated(UserId, RecommendationId)`

---

## 数据库设计

### 核心表结构

#### 用户相关表

**users（用户表）**
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT UUID(),
    email VARCHAR(255) UNIQUE NOT NULL,
    username VARCHAR(50) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX idx_email (email),
    INDEX idx_username (username)
);
```

**user_pantries（用户食材库）**
```sql
CREATE TABLE user_pantries (
    id UUID PRIMARY KEY DEFAULT UUID(),
    user_id UUID NOT NULL,
    ingredient_id UUID NOT NULL,
    amount DECIMAL(10,2) NOT NULL,
    unit VARCHAR(20) NOT NULL,
    expires_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id)
);
```

#### 食材相关表

**ingredients（食材表）**
```sql
CREATE TABLE ingredients (
    id UUID PRIMARY KEY DEFAULT UUID(),
    name VARCHAR(255) NOT NULL,
    category VARCHAR(50) NOT NULL,
    shelf_life_days INT,
    calories_per_100g DECIMAL(10,2),
    protein DECIMAL(10,2),
    fat DECIMAL(10,2),
    carbohydrates DECIMAL(10,2),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_name (name),
    INDEX idx_category (category)
);
```

#### 菜谱相关表

**recipes（菜谱表）**
```sql
CREATE TABLE recipes (
    id UUID PRIMARY KEY DEFAULT UUID(),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    difficulty VARCHAR(20) NOT NULL,
    cooking_time_minutes INT NOT NULL,
    servings INT NOT NULL,
    created_by UUID NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (created_by) REFERENCES users(id),
    INDEX idx_difficulty (difficulty)
);
```

**recipe_ingredients（菜谱食材关联表）**
```sql
CREATE TABLE recipe_ingredients (
    id UUID PRIMARY KEY DEFAULT UUID(),
    recipe_id UUID NOT NULL,
    ingredient_id UUID NOT NULL,
    amount DECIMAL(10,2) NOT NULL,
    unit VARCHAR(20) NOT NULL,
    optional BOOLEAN DEFAULT FALSE,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    INDEX idx_recipe_id (recipe_id)
);
```

**recipe_steps（菜谱步骤表）**
```sql
CREATE TABLE recipe_steps (
    id UUID PRIMARY KEY DEFAULT UUID(),
    recipe_id UUID NOT NULL,
    step_order INT NOT NULL,
    instruction TEXT NOT NULL,
    duration_minutes INT,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    UNIQUE KEY uk_recipe_order (recipe_id, step_order)
);
```

**user_favorites（用户收藏表）**
```sql
CREATE TABLE user_favorites (
    user_id UUID NOT NULL,
    recipe_id UUID NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, recipe_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
);
```

#### 推荐相关表

**recommendation_history（推荐历史）**
```sql
CREATE TABLE recommendation_history (
    id UUID PRIMARY KEY DEFAULT UUID(),
    user_id UUID NOT NULL,
    available_ingredients JSON,
    matched_recipes JSON,
    ai_generated BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id)
);
```

### ER图

```
users ||--o{ user_pantries : 拥有
users ||--o{ recipes : 创建
users ||--o{ user_favorites : 收藏
users ||--o{ recommendation_history : 推荐

ingredients ||--o{ user_pantries : 被使用
ingredients ||--o{ recipe_ingredients : 用于

recipes ||--o{ recipe_ingredients : 包含
recipes ||--o{ recipe_steps : 步骤
recipes ||--o{ user_favorites : 被收藏
```

---

## 应用架构

### 分层架构

```
src/
├── domain/                    # 领域层（零外部依赖）
│   ├── recipe/               # 菜谱聚合
│   ├── ingredient/           # 食材聚合
│   ├── user/                 # 用户聚合
│   ├── recommendation/       # 推荐聚合
│   └── shared/               # 共享领域组件
│
├── application/              # 应用层（用例编排）
│   ├── recipe/               # 菜谱用例
│   ├── ingredient/           # 食材用例
│   ├── user/                 # 用户用例
│   ├── recommendation/       # 推荐用例
│   └── shared/
│
├── infrastructure/           # 基础设施层（适配器）
│   ├── persistence/          # 持久化适配器
│   ├── http/                 # HTTP适配器
│   ├── ai/                   # AI服务适配器
│   └── config/               # 配置管理
│
└── main.rs                   # 应用入口
```

### 依赖规则

```
Infrastructure → Application → Domain
     ↓              ↓            ↓
   适配器         用例        核心业务
```

**关键原则：**
- Domain层零外部依赖
- Infrastructure依赖Application接口
- Application依赖Domain接口
- 所有依赖指向内层

---

## 技术栈

### 核心依赖

**Web框架：**
- Axum 0.7 - 异步Web框架
- Tokio - 异步运行时
- Tower - 中间件生态

**数据库：**
- SeaORM 1.0 - 异步ORM
- MySQL 8.0 - 数据库
- SeaORM Migration - 数据库迁移

**认证：**
- jsonwebtoken - JWT认证
- bcrypt - 密码哈希

**AI集成：**
- reqwest - HTTP客户端
- Claude API - AI菜谱生成

**工具库：**
- serde/serde_json - 序列化
- uuid - 唯一标识符
- chrono - 时间处理
- anyhow/thiserror - 错误处理
- tracing - 日志系统
- config/dotenv - 配置管理

---

## 实现阶段规划

### 第一阶段：基础功能
1. 项目脚手架搭建
2. 数据库连接和迁移
3. 用户认证（注册/登录）
4. 食材CRUD
5. 菜谱CRUD
6. 用户食材库管理

### 第二阶段：推荐功能
7. 基于规则匹配的推荐引擎
8. 推荐API端点

### 第三阶段：AI增强
9. Claude API集成
10. AI生成菜谱功能

### 第四阶段：优化部署
11. Docker容器化
12. 测试覆盖
13. 性能优化

---

## 成功标准

### 功能完整性
- ✅ 用户可以注册登录
- ✅ 用户可以管理食材库存
- ✅ 用户可以创建和管理菜谱
- ✅ 系统能基于库存推荐菜谱
- ✅ 系统能生成AI菜谱（可选）

### 代码质量
- DDD分层清晰，依赖规则正确
- 单元测试覆盖率 > 80%
- 无SQL注入等安全漏洞
- 日志记录完善

### 性能指标
- API响应时间 < 200ms（P95）
- 支持1000并发用户
- 数据库连接池配置合理

---

## 风险与挑战

### 技术风险
1. **推荐算法复杂度** - 食材匹配逻辑需要优化
   - 缓解：使用索引和预计算

2. **AI API成本** - Claude API调用可能产生费用
   - 缓解：提供非AI选项，限制调用频率

3. **Rust学习曲线** - 所有权和借用机制
   - 缓解：遵循最佳实践，使用克隆优化

### 架构风险
1. **过度设计** - DDD可能过于复杂
   - 缓解：保持简单，YAGNI原则

2. **性能瓶颈** - ORM性能可能不如原生SQL
   - 缓解：关键查询使用原生SQL

---

## 后续改进方向

1. **社交功能** - 用户关注、菜谱分享
2. **膳食规划** - 周菜单生成
3. **购物清单** - 自动生成购物清单
4. **营养分析** - 营养成分计算
5. **图片上传** - 菜谱图片管理
6. **全文搜索** - 菜谱全文搜索
7. **缓存优化** - Redis缓存热点数据
8. **消息队列** - 异步处理AI请求

---

**文档版本历史：**
- v1.0.0 (2025-03-14) - 初始设计文档
