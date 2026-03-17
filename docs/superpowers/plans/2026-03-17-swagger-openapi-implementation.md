# Swagger/OpenAPI 文档集成实施计划

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为 Bean Cooking 项目添加 Swagger UI，支持中文 API 文档和 JWT 认证测试

**Architecture:** 使用 utoipa 库通过宏自动生成 OpenAPI 规范，集成 utoipa-swagger-ui 提供 `/swagger` 路由

**Tech Stack:** Rust, Axum, utoipa 5.x, utoipa-swagger-ui 8.x

**Status:** ✅ 已完成 (2026-03-17)

---

## 文件结构

| 文件 | 操作 | 说明 | 状态 |
|------|------|------|------|
| `Cargo.toml` | 修改 | 添加 utoipa 依赖 | ✅ |
| `src/lib.rs` | 修改 | 添加 OpenApi 配置 | ✅ |
| `src/domain/ingredient/entity.rs` | 修改 | 添加 ToSchema 宏 | ✅ |
| `src/domain/ingredient/value_objects.rs` | 修改 | 添加 ToSchema 宏 | ✅ |
| `src/infrastructure/http/ingredient_handler.rs` | 修改 | 添加 utoipa::path 宏和 ToSchema | ✅ |
| `src/infrastructure/http/routes.rs` | 修改 | 集成 Swagger UI 路由 | ✅ |

---

## 完成检查清单

- [x] 添加 utoipa 和 utoipa-swagger-ui 依赖
- [x] 为 Ingredient 实体和值对象添加 ToSchema 宏
- [x] 为 ingredient_handler 的 Request DTO 添加 ToSchema
- [x] 为 ingredient_handler 的方法添加 utoipa::path 宏（改为独立函数）
- [x] 在 routes.rs 中配置 OpenAPI 文档结构
- [x] 添加 SecurityAddon 实现 JWT Bearer 认证
- [x] 集成 Swagger UI 到 /swagger 路由
- [x] 代码编译通过 (cargo check)

---

## 实施说明

### 重要变更

由于 `#[utoipa::path]` 宏不能直接用于 `impl` 块内的方法，我们进行了以下重构：

1. **Handler 方法改为独立函数**: 将 `IngredientHandler` 的方法移出 `impl` 块，改为独立函数
2. **AppState 添加 Clone**: 为 `AppState` 添加了 `#[derive(Clone)]`
3. **路由引用更新**: 在 routes.rs 中引用独立函数而不是方法

### 访问方式

启动服务器后，可通过以下地址访问：
- Swagger UI: http://localhost:3000/swagger
- OpenAPI JSON: http://localhost:3000/api-docs/openapi.json

### 注意事项

- utoipa-swagger-ui 构建时需要从 GitHub 下载 Swagger UI 资源，需要网络连接
- 如果网络受限，可以设置代理或预先下载资源
