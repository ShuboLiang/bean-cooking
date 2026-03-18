# 食材模块代码审查报告

> 审查日期：2026-03-19
> 审查范围：食材（Ingredient）模块全部代码，包括领域层、应用层、基础设施层

---

## 总体评价

食材模块展现了扎实的 DDD 架构，领域层、应用层、基础设施层分离清晰。代码组织良好，用例间结构一致，包含有意义的单元测试。但存在若干安全、数据完整性和架构一致性问题需要修复。

---

## Critical 级别（必须修复）

### [ ] C-1: 所有列表查询无分页

**位置**: `ingredient_repository_impl.rs` — `list_all`, `find_visible_by_user`, `find_by_creator`, `find_public`, `find_by_category`

所有查询使用 `.all(&self.db)` 拉取全表，无 limit/offset。数据量增长后单次请求可拉取百万行，导致 OOM 或 DoS。

**建议**: 添加分页参数（page/page_size 或 cursor），使用 `.limit().offset()` 限制返回量。

### [ ] C-2: CORS 配置完全放开

**位置**: `routes.rs`

```rust
.layer(CorsLayer::permissive())
```

允许所有来源、所有方法、所有请求头。开发阶段可接受，但上线前必须收紧。

**建议**: 配置化 CORS，限制允许的来源列表。

### [ ] C-3: 字符串输入无长度限制

**位置**: `entity.rs` — `Ingredient::new` 仅检查 name 非空，`category` 无验证

攻击者可提交超大字符串（MB 级别），存储到数据库并原样返回。

**建议**: 对 `name`、`category` 等字段添加最大长度限制（如 name ≤ 100, category ≤ 50）。

---

## Important 级别（建议修复）

### [ ] I-1: Handler 直接返回领域实体

**位置**: `ingredient_handler.rs` — 所有 handler 返回 `Result<Json<Ingredient>, ApiError>`

领域实体 `Ingredient` 的 `created_by`（用户 UUID）和 `created_at` 直接暴露给客户端。`queries.rs` 中已定义了 `IngredientSummary` 和 `IngredientDetailResponse` DTO，但从未使用。

**建议**: Handler 应返回 DTO，不直接序列化领域实体。

### [ ] I-2: PantryItem 未持久化

**位置**: `quick_create_add_pantry.rs`

用例创建了 `PantryItem` 并返回，但从未调用 save。PantryItem 添加被静默丢失。

**建议**: 注入 PantryRepository 或在用例中持久化。

### [ ] I-3: f64 到 f32 静默精度丢失

**位置**: `quick_create_add_pantry.rs` 第 46、74 行

```rust
cmd.amount as f32
```

`QuickCreateAndAddToPantryCommand` 的 `amount` 是 `f64`，`PantryItem` 期望 `f32`，强转会静默截断。

**建议**: 统一类型，命令和值对象都使用 `f32`。

### [ ] I-4: 领域实体依赖序列化框架

**位置**: `entity.rs`, `value_objects.rs`

```rust
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
```

领域层不应依赖 `serde` 和 `utoipa`（基础设施关注点）。

**建议**: 将序列化派生移到 DTO 层，或使用独立的 "表示层" 模型。

### [ ] I-5: 领域事件被创建但从未派发

所有用例构造 `IngredientEvent` 并返回，Handler 用 `_event` 丢弃。无事件总线或消费者。

**建议**: 接入事件总线，或暂时移除以减少复杂度。

### [ ] I-6: IngredientCategory 枚举未使用

**位置**: `entity.rs` 第 30-39 行

```rust
pub enum IngredientCategory {
    蔬菜, 肉类, 海鲜, ...
}
```

实际 `category` 字段是 `String` 类型，此枚举为死代码。

**建议**: 删除或在实现中启用（替换 String 为枚举）。

### [ ] I-7: save() 始终 INSERT，更新会崩溃

**位置**: `ingredient_repository_impl.rs` 第 89-98 行

```rust
active_model.insert(&self.db).await
```

`UpdateIngredientUseCase` 和 `ToggleIngredientVisibilityUseCase` 都调用 `save`，但 `save` 只执行 INSERT。更新时会主键冲突。

**建议**: 使用 upsert（`insert...on duplicate key update`）或根据是否存在选择 insert/update。

### [ ] I-8: Decimal 转 f32 经字符串中转

**位置**: `ingredient_repository_impl.rs` 第 56-68 行

```rust
d.to_string().parse().unwrap_or(0.0)
```

精度丢失且 `unwrap_or(0.0)` 静默吞掉解析错误。

**建议**: 使用 `rust_decimal` 的直接转换方法或 `TryInto<f32>`。

### [ ] I-9: 全量加载后 Rust 侧过滤

**位置**: `quick_create_add_pantry.rs` — `find_by_name_and_creator`

加载用户全部食材到内存，再用 `.find()` 过滤。Repository 已有 `find_by_name` 方法。

**建议**: 在 Repository 中添加 `find_by_name_and_creator` 方法，使用 SQL WHERE 查询。

### [ ] I-10: 无法将可选字段清除为 None

**位置**: `update_ingredient.rs`

`UpdateIngredientCommand` 的 `shelf_life_days: Option<u32>` 无法区分"不更新"和"设为 None"。

**建议**: 使用 `Option<Option<u32>>`（外层表示是否传入，内层表示值）。

### [ ] I-11: 多操作用例无事务

**位置**: `quick_create_and_add_to_pantry.rs`

创建食材 + 添加到库存应原子执行，当前无事务包裹。

**建议**: 实现库存持久化时使用 `db.transaction()`。

### [ ] I-12: 数据库索引未确认

查询依赖 `created_by`、`is_public`、`name`、`(name, created_by)` 过滤，但未确认对应索引是否存在。

**建议**: 检查迁移文件，确保关键查询列有索引。

### [ ] I-13: POST 返回 200 而非 201

**位置**: `ingredient_handler.rs` utoipa 注解

创建资源应返回 `201 Created`。

### [ ] I-14: 路由参数语法可能不匹配

**位置**: `routes.rs`

```rust
.route("/api/ingredients/:id", ...)
```

Axum 标准语法是 `{id}`，需确认 `:id` 是否被正确解析。

### [ ] I-15: PUT 用于部分更新

**位置**: `ingredient_handler.rs`

更新端点使用 PUT，但请求体所有字段可选（部分更新语义），应为 PATCH。

### [ ] I-16: 4/5 用例零测试覆盖

`CreateIngredientUseCase`、`UpdateIngredientUseCase`、`DeleteIngredientUseCase`、`ToggleIngredientVisibilityUseCase` 无测试。

**建议**: 补充核心场景测试（重复名、空名、无权限更新、删除被引用食材等）。

### [ ] I-17: Repository 实现未测试

`IngredientRepositoryImpl` 的 SQL 查询、Decimal 转换、实体映射未测试。

---

## Suggestion 级别（可选改进）

| 状态 | ID  | 建议                                                     |
| ---- | --- | -------------------------------------------------------- |
| [ ]  | S-1 | 名称唯一性检查可作为领域服务                             |
| [ ]  | S-2 | 错误消息中英文混用，应统一                               |
| [ ]  | S-3 | `Ingredient::new` 未验证 `category` 非空                 |
| [ ]  | S-4 | `NutritionInfo` 默认全零可能造成误导                     |
| [ ]  | S-5 | `PantryItem`（用户领域）被食材应用层直接引用，跨聚合依赖 |
| [ ]  | S-6 | 硬删除可能因外键约束失败，考虑软删除                     |
| [ ]  | S-7 | 列表端点无响应包装（`{data, total}`），不利于扩展分页    |
| [ ]  | S-8 | 现有测试可扩展：负数、超大量、Unicode、并发竞态          |

---

## 修复优先级

### 立即修复

- [ ] **I-7** — save/upsert bug（更新操作会崩溃）
- [ ] **I-14** — 路由语法确认（`:id` vs `{id}`）
- [ ] **C-1** — 列表查询添加分页

### 合并前修复

- [ ] **I-1** — Handler 返回 DTO，不直接序列化领域实体
- [ ] **C-3** — 字符串输入添加长度限制
- [ ] **I-9** — 用 SQL WHERE 替代全量加载后 Rust 过滤
- [ ] **I-10** — 支持将可选字段清除为 None
- [ ] **I-8** — Decimal 转 f32 修正
- [ ] **I-16** — 补充 4 个核心用例的单元测试
- [ ] **I-17** — 补充 Repository 实现测试

### 下个迭代

- [ ] **C-2** — CORS 收紧为配置化
- [ ] **I-2** — PantryItem 持久化
- [ ] **I-3** — f64/f32 类型统一
- [ ] **I-4** — 领域实体移除 serde/utoipa 依赖
- [ ] **I-5** — 事件派发机制
- [ ] **I-6** — 删除或启用 IngredientCategory 枚举
- [ ] **I-11** — 多操作用例添加事务
- [ ] **I-12** — 确认数据库索引
- [ ] **I-13** — POST 返回 201 Created
- [ ] **I-15** — PUT 改为 PATCH
