# User Application Layer UseCase 重构设计

> **目标**: 将 `AuthenticationService` 重构为与 `ingredient` 模块一致的用例模式

## 背景

当前 `application/user` 模块使用传统的服务模式（`AuthenticationService`），而 `application/ingredient` 模块使用更符合 DDD 的用例模式。本设计旨在统一命名规范。

## 当前结构

```
src/application/user/
└── authentication_service.rs  # AuthenticationService trait + BcryptAuthenticationService 实现
    ├── register()
    ├── login()
    └── hash_password()
```

## 目标结构

```
src/application/user/
├── mod.rs                    # 模块导出
├── commands.rs               # Command DTOs
├── register_user.rs          # RegisterUserUseCase
├── login_user.rs             # LoginUserUseCase
└── password.rs               # 密码哈希 + JWT 工具函数
```

## 文件职责

| 文件               | 职责                                                           |
| ------------------ | -------------------------------------------------------------- |
| `commands.rs`      | 定义 `RegisterUserCommand`, `LoginUserCommand`                 |
| `register_user.rs` | 用户注册用例，返回 `User` 和领域事件                           |
| `login_user.rs`    | 用户登录用例，返回 `User` 和 JWT token                         |
| `password.rs`      | `hash_password()`, `verify_password()`, `generate_jwt_token()` |

## 接口设计

### Command DTOs

```rust
// commands.rs
pub struct RegisterUserCommand {
    pub email: String,
    pub username: String,
    pub password: String,
}

pub struct LoginUserCommand {
    pub email: String,
    pub password: String,
}
```

### RegisterUserUseCase

```rust
pub struct RegisterUserUseCase<R: UserRepository> {
    user_repo: R,
}

impl<R: UserRepository> RegisterUserUseCase<R> {
    pub fn new(user_repo: R) -> Self;

    pub async fn execute(
        &self,
        cmd: RegisterUserCommand,
    ) -> Result<(User, UserEvent)>;
}
```

### LoginUserUseCase

```rust
pub struct LoginUserUseCase<R: UserRepository> {
    user_repo: R,
    jwt_secret: String,
}

impl<R: UserRepository> LoginUserUseCase<R> {
    pub fn new(user_repo: R, jwt_secret: String) -> Self;

    pub async fn execute(
        &self,
        cmd: LoginUserCommand,
    ) -> Result<(User, String)>;
}
```

### Password 工具模块

```rust
// password.rs
pub fn hash_password(password: &str) -> Result<String>;
pub fn verify_password(password: &str, hash: &str) -> bool;
pub fn generate_jwt_token(user_id: &Uuid, jwt_secret: &str) -> Result<String>;
```

## 迁移步骤

1. 创建 `commands.rs` - 定义 Command DTOs
2. 创建 `password.rs` - 提取密码和 JWT 工具函数
3. 创建 `register_user.rs` - 实现 RegisterUserUseCase
4. 创建 `login_user.rs` - 实现 LoginUserUseCase
5. 更新 `mod.rs` - 导出新模块
6. 更新依赖方 - 修改 HTTP handlers 等调用方
7. 删除 `authentication_service.rs`

## 与 ingredient 模块对比

| 方面        | ingredient        | user (重构后)         |
| ----------- | ----------------- | --------------------- |
| 组织方式    | 用例              | 用例                  |
| 命名风格    | `*UseCase`        | `*UseCase`            |
| Command DTO | `commands.rs`     | `commands.rs`         |
| 返回值      | `(Entity, Event)` | `(User, Event/Token)` |

## 影响范围

- `src/application/user/mod.rs` - 更新导出
- `src/infrastructure/http/routes.rs` - 更新调用方式（如果存在）
- `tests/` - 更新测试（如果存在）
