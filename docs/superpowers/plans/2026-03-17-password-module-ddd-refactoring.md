# Password 模块 DDD 架构重构实施计划

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将 `application/user/password.rs` 按照DDD原则重构到正确的层次

**Architecture:** 在 domain 层定义 PasswordHasher 和 TokenGenerator traits，在 infrastructure 层实现具体逻辑，application 层用例依赖接口而非实现

**Tech Stack:** Rust, bcrypt, jsonwebtoken, chrono, async-trait

---

## 文件结构

```
src/
├── domain/user/services/
│   ├── mod.rs                   # 新建 - 导出 services
│   └── password_hasher.rs       # 新建 - PasswordHasher + TokenGenerator traits
│
├── infrastructure/crypto/
│   ├── mod.rs                   # 新建 - 导出 crypto
│   └── bcrypt_jwt_adapter.rs    # 新建 - 实现 traits
│
├── application/user/
│   ├── mod.rs                   # 修改 - 移除 password 模块
│   ├── register_user.rs         # 修改 - 使用泛型参数
│   └── login_user.rs            # 修改 - 使用泛型参数
│
└── application/user/password.rs # 删除
```

---

## Chunk 1: Domain 层 - 定义接口

### Task 1: 创建 domain/user/services 模块

**Files:**
- Create: `src/domain/user/services/mod.rs`
- Create: `src/domain/user/services/password_hasher.rs`
- Modify: `src/domain/user/mod.rs`

- [x] **Step 1: 创建 services/mod.rs**

```rust
mod password_hasher;

pub use password_hasher::*;
```

- [x] **Step 2: 创建 password_hasher.rs - 定义 traits**

```rust
use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::shared::errors::Result;

/// 密码哈希服务接口
#[async_trait]
pub trait PasswordHasher: Send + Sync {
    /// 哈希密码
    fn hash(&self, password: &str) -> Result<String>;

    /// 验证密码
    fn verify(&self, password: &str, hash: &str) -> bool;
}

/// Token 生成服务接口
#[async_trait]
pub trait TokenGenerator: Send + Sync {
    /// 为用户生成 JWT token
    fn generate(&self, user_id: &Uuid) -> Result<String>;
}
```

- [x] **Step 3: 更新 domain/user/mod.rs 添加 services 模块**

在 `src/domain/user/mod.rs` 中添加:

```rust
pub mod services;

pub use services::*;
```

- [x] **Step 4: 验证编译**

Run: `cargo check`
Expected: 编译通过

- [x] **Step 5: 提交**

```bash
git add src/domain/user/services/
git commit -m "feat(domain): 添加 PasswordHasher 和 TokenGenerator traits"
```

---

## Chunk 2: Infrastructure 层 - 实现接口

### Task 2: 创建 infrastructure/crypto 模块

**Files:**
- Create: `src/infrastructure/crypto/mod.rs`
- Create: `src/infrastructure/crypto/bcrypt_jwt_adapter.rs`
- Modify: `src/infrastructure/mod.rs`

- [x] **Step 1: 创建 crypto/mod.rs**

```rust
mod bcrypt_jwt_adapter;

pub use bcrypt_jwt_adapter::*;
```

- [x] **Step 2: 创建 bcrypt_jwt_adapter.rs - 实现 traits**

```rust
use uuid::Uuid;
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Serialize, Deserialize};
use chrono::{Duration, Utc};

use crate::domain::user::services::{PasswordHasher, TokenGenerator};
use crate::domain::shared::errors::{DomainError, Result};

/// Bcrypt + JWT 适配器
pub struct BcryptJwtAdapter {
    jwt_secret: String,
}

impl BcryptJwtAdapter {
    pub fn new(jwt_secret: String) -> Self {
        Self { jwt_secret }
    }
}

impl PasswordHasher for BcryptJwtAdapter {
    fn hash(&self, password: &str) -> Result<String> {
        bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .map_err(|e| DomainError::Validation(format!("密码哈希失败: {}", e)))
    }

    fn verify(&self, password: &str, hash: &str) -> bool {
        bcrypt::verify(password, hash).unwrap_or(false)
    }
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

impl TokenGenerator for BcryptJwtAdapter {
    fn generate(&self, user_id: &Uuid) -> Result<String> {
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
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        ).map_err(|e| DomainError::Validation(format!("生成 token 失败: {}", e)))
    }
}
```

- [x] **Step 3: 更新 infrastructure/mod.rs 添加 crypto 模块**

在 `src/infrastructure/mod.rs` 中添加:

```rust
pub mod crypto;

pub use crypto::*;
```

- [x] **Step 4: 验证编译**

Run: `cargo check`
Expected: 编译通过

- [x] **Step 5: 提交**

```bash
git add src/infrastructure/crypto/
git commit -m "feat(infra): 实现 BcryptJwtAdapter"
```

---

## Chunk 3: Application 层 - 修改用例

### Task 3: 修改 RegisterUserUseCase 使用泛型

**Files:**
- Modify: `src/application/user/register_user.rs`

- [x] **Step 1: 更新 register_user.rs 使用泛型参数**

```rust
use crate::application::user::commands::RegisterUserCommand;
use crate::domain::user::entity::User;
use crate::domain::user::events::UserEvent;
use crate::domain::user::repository::UserRepository;
use crate::domain::user::services::PasswordHasher;
use crate::domain::shared::errors::{DomainError, Result};

/// 用户注册用例
pub struct RegisterUserUseCase<R: UserRepository, H: PasswordHasher> {
    user_repo: R,
    password_hasher: H,
}

impl<R: UserRepository, H: PasswordHasher> RegisterUserUseCase<R, H> {
    pub fn new(user_repo: R, password_hasher: H) -> Self {
        Self { user_repo, password_hasher }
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
        let password_hash = self.password_hasher.hash(&cmd.password)?;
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

### Task 4: 修改 LoginUserUseCase 使用泛型

**Files:**
- Modify: `src/application/user/login_user.rs`

- [x] **Step 1: 更新 login_user.rs 使用泛型参数**

```rust
use crate::application::user::commands::LoginUserCommand;
use crate::domain::user::entity::User;
use crate::domain::user::repository::UserRepository;
use crate::domain::user::services::{PasswordHasher, TokenGenerator};
use crate::domain::shared::errors::{DomainError, Result};

/// 用户登录用例
pub struct LoginUserUseCase<R: UserRepository, H: PasswordHasher, T: TokenGenerator> {
    user_repo: R,
    password_hasher: H,
    token_generator: T,
}

impl<R: UserRepository, H: PasswordHasher, T: TokenGenerator> LoginUserUseCase<R, H, T> {
    pub fn new(user_repo: R, password_hasher: H, token_generator: T) -> Self {
        Self { user_repo, password_hasher, token_generator }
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
        if !self.password_hasher.verify(&cmd.password, &user.password_hash) {
            return Err(DomainError::Unauthorized);
        }

        // 3. 生成 JWT token
        let token = self.token_generator.generate(&user.id)?;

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
git commit -m "refactor(app): 用例改用泛型依赖 PasswordHasher 和 TokenGenerator"
```

---

## Chunk 4: 清理与验证

### Task 5: 删除旧文件并更新导出

**Files:**
- Delete: `src/application/user/password.rs`
- Modify: `src/application/user/mod.rs`

- [x] **Step 1: 删除 application/user/password.rs**

```bash
rm src/application/user/password.rs
```

- [x] **Step 2: 更新 application/user/mod.rs 移除 password 模块**

```rust
mod commands;
mod register_user;
mod login_user;

pub use commands::*;
pub use register_user::RegisterUserUseCase;
pub use login_user::LoginUserUseCase;
```

- [x] **Step 3: 验证编译**

Run: `cargo check`
Expected: 编译通过

- [x] **Step 4: 运行测试**

Run: `cargo test`
Expected: 所有测试通过

- [x] **Step 5: 提交**

```bash
git add -A
git commit -m "refactor: 移除 application 层的 password 模块，完成 DDD 架构重构"
```

---

## 验证清单

- [ ] `cargo check` 编译通过
- [ ] `cargo test` 测试通过
- [ ] Domain 层不依赖 bcrypt/jsonwebtoken
- [ ] Application 层只依赖 traits
- [ ] Infrastructure 层实现 traits
