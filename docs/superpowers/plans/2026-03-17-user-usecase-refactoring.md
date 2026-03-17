# User Application Layer UseCase 重构实施计划

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将 `AuthenticationService` 重构为与 `ingredient` 模块一致的用例模式

**Architecture:** 提取密码/JWT 工具函数为独立模块，创建 `RegisterUserUseCase` 和 `LoginUserUseCase` 两个独立用例，遵循 DDD 用例模式

**Tech Stack:** Rust, async-trait, bcrypt, jsonwebtoken, chrono

---

## 文件结构

```
src/application/user/
├── mod.rs                    # 更新导出
├── commands.rs               # 新建 - Command DTOs
├── register_user.rs          # 新建 - RegisterUserUseCase
├── login_user.rs             # 新建 - LoginUserUseCase
├── password.rs               # 新建 - 密码/JWT 工具函数
└── authentication_service.rs # 删除
```

---

## Chunk 1: 基础设施 - Commands 和 Password 模块

### Task 1: 创建 Command DTOs

**Files:**

- Create: `src/application/user/commands.rs`

- [x] **Step 1: 创建 commands.rs 文件**

```rust
use serde::Deserialize;

/// 注册用户命令
#[derive(Debug, Deserialize)]
pub struct RegisterUserCommand {
    pub email: String,
    pub username: String,
    pub password: String,
}

/// 登录用户命令
#[derive(Debug, Deserialize)]
pub struct LoginUserCommand {
    pub email: String,
    pub password: String,
}
```

- [x] **Step 2: 验证编译**

Run: `cargo check`
Expected: 编译通过

---

### Task 2: 创建 Password 工具模块

**Files:**

- Create: `src/application/user/password.rs`

- [x] **Step 1: 创建 password.rs 文件**

```rust
use uuid::Uuid;
use crate::domain::shared::errors::{DomainError, Result};

/// 哈希密码
pub fn hash_password(password: &str) -> Result<String> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST)
        .map_err(|e| DomainError::Validation(format!("密码哈希失败: {}", e)))
}

/// 验证密码
pub fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}

/// 生成 JWT token
pub fn generate_jwt_token(user_id: &Uuid, jwt_secret: &str) -> Result<String> {
    use jsonwebtoken::{encode, Header, EncodingKey};
    use serde::{Serialize, Deserialize};
    use chrono::{Duration, Utc};

    #[derive(Serialize, Deserialize)]
    struct Claims {
        sub: String,
        exp: usize,
        iat: usize,
    }

    let now = Utc::now();
    let exp = (now + Duration::hours(24)).timestamp() as usize;
    let iat = now.timestamp() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        exp,
        iat,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    ).map_err(|e| DomainError::Validation(format!("生成 token 失败: {}", e)))
}
```

- [x] **Step 2: 验证编译**

Run: `cargo check`
Expected: 编译通过

- [x] **Step 3: 提交**

```bash
git add src/application/user/commands.rs src/application/user/password.rs
git commit -m "feat(user): 添加 commands 和 password 模块"
```

---

## Chunk 2: 用例实现

### Task 3: 创建 RegisterUserUseCase

**Files:**

- Create: `src/application/user/register_user.rs`

- [x] **Step 1: 创建 register_user.rs 文件**

```rust
use crate::application::user::commands::RegisterUserCommand;
use crate::application::user::password::hash_password;
use crate::domain::user::entity::User;
use crate::domain::user::events::UserEvent;
use crate::domain::user::repository::UserRepository;
use crate::domain::shared::errors::{DomainError, Result};

/// 用户注册用例
pub struct RegisterUserUseCase<R: UserRepository> {
    user_repo: R,
}

impl<R: UserRepository> RegisterUserUseCase<R> {
    pub fn new(user_repo: R) -> Self {
        Self { user_repo }
    }

    pub async fn execute(
        &self,
        cmd: RegisterUserCommand,
    ) -> Result<(User, UserEvent)> {
        // 1. 验证输入
        if cmd.email.is_empty() || !cmd.email.contains('@') {
            return Err(DomainError::Validation("邮箱格式不正确".to_string()));
        }
        if cmd.username.len() < 3 || cmd.username.len() > 20 {
            return Err(DomainError::Validation("用户名长度必须在 3-20 个字符之间".to_string()));
        }
        if cmd.password.len() < 6 {
            return Err(DomainError::Validation("密码长度至少需要 6 个字符".to_string()));
        }

        // 2. 检查邮箱和用户名是否已存在
        if self.user_repo.exists_by_email(&cmd.email).await? {
            return Err(DomainError::AlreadyExists("邮箱已被使用".to_string()));
        }
        if self.user_repo.exists_by_username(&cmd.username).await? {
            return Err(DomainError::AlreadyExists("用户名已被使用".to_string()));
        }

        // 3. 创建用户
        let password_hash = hash_password(&cmd.password)?;
        let (user, _event) = User::new(
            cmd.email,
            cmd.username,
            password_hash,
        )?;

        // 4. 保存用户
        self.user_repo.save(&user).await?;

        // 5. 发布领域事件
        let event = UserEvent::UserRegistered { user_id: user.id };

        Ok((user, event))
    }
}
```

- [x] **Step 2: 验证编译**

Run: `cargo check`
Expected: 编译通过

---

### Task 4: 创建 LoginUserUseCase

**Files:**

- Create: `src/application/user/login_user.rs`

- [x] **Step 1: 创建 login_user.rs 文件**

```rust
use crate::application::user::commands::LoginUserCommand;
use crate::application::user::password::{verify_password, generate_jwt_token};
use crate::domain::user::entity::User;
use crate::domain::user::repository::UserRepository;
use crate::domain::shared::errors::{DomainError, Result};

/// 用户登录用例
pub struct LoginUserUseCase<R: UserRepository> {
    user_repo: R,
    jwt_secret: String,
}

impl<R: UserRepository> LoginUserUseCase<R> {
    pub fn new(user_repo: R, jwt_secret: String) -> Self {
        Self { user_repo, jwt_secret }
    }

    pub async fn execute(
        &self,
        cmd: LoginUserCommand,
    ) -> Result<(User, String)> {
        // 1. 查找用户
        let user = self.user_repo
            .find_by_email(&cmd.email)
            .await?
            .ok_or_else(|| DomainError::NotFound("用户不存在".to_string()))?;

        // 2. 验证密码
        if !verify_password(&cmd.password, &user.password_hash) {
            return Err(DomainError::Unauthorized);
        }

        // 3. 生成 JWT token
        let token = generate_jwt_token(&user.id, &self.jwt_secret)?;

        Ok((user, token))
    }
}
```

- [x] **Step 2: 验证编译**

Run: `cargo check`
Expected: 编译通过

- [x] **Step 3: 提交**

```bash
git add src/application/user/register_user.rs src/application/user/login_user.rs
git commit -m "feat(user): 添加 RegisterUserUseCase 和 LoginUserUseCase"
```

---

## Chunk 3: 模块整合与清理

### Task 5: 更新模块导出

**Files:**

- Modify: `src/application/user/mod.rs`

- [x] **Step 1: 更新 mod.rs**

```rust
mod commands;
mod password;
mod register_user;
mod login_user;

pub use commands::*;
pub use register_user::RegisterUserUseCase;
pub use login_user::LoginUserUseCase;
```

- [x] **Step 2: 验证编译**

Run: `cargo check`
Expected: 编译通过

---

### Task 6: 删除旧文件

**Files:**

- Delete: `src/application/user/authentication_service.rs`

- [x] **Step 1: 删除 authentication_service.rs**

```bash
rm src/application/user/authentication_service.rs
```

- [x] **Step 2: 验证编译**

Run: `cargo check`
Expected: 编译通过

- [x] **Step 3: 运行测试**

Run: `cargo test`
Expected: 所有测试通过

- [x] **Step 4: 提交**

```bash
git add -A
git commit -m "refactor(user): 重构为用例模式，统一命名规范"
```

---

## 验证清单

- [ ] `cargo check` 编译通过
- [ ] `cargo test` 测试通过
- [ ] `cargo clippy` 无警告
- [ ] 文件结构与 ingredient 模块一致
