# Password 模块 DDD 架构重构设计

> **目标**: 将 `application/user/password.rs` 按照DDD原则重构到正确的层次

## 问题分析

当前 `password.rs` 放在 `application/user/` 层，包含：
- `hash_password()` - bcrypt 密码哈希
- `verify_password()` - 密码验证
- `generate_jwt_token()` - JWT 生成

**问题**: 这些是技术实现细节，不应该在 application 层。

## DDD 分层原则

```
Domain (核心)        ← 定义接口（traits）
    ↑
Application (用例)   ← 依赖接口，不依赖实现
    ↑
Infrastructure (适配器) ← 实现接口
```

## 目标结构

```
src/
├── domain/user/
│   ├── mod.rs
│   ├── entity.rs
│   ├── value_objects.rs
│   ├── events.rs
│   ├── repository.rs
│   └── services/
│       ├── mod.rs
│       └── password_hasher.rs    # PasswordHasher + TokenGenerator traits
│
├── application/user/
│   ├── mod.rs
│   ├── commands.rs
│   ├── register_user.rs          # 依赖 PasswordHasher trait
│   └── login_user.rs             # 依赖 PasswordHasher + TokenGenerator
│
└── infrastructure/
    ├── mod.rs
    └── crypto/
        ├── mod.rs
        └── bcrypt_jwt_adapter.rs # 实现 traits
```

## 接口设计

### Domain 层 - 接口定义

```rust
// domain/user/services/password_hasher.rs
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

### Infrastructure 层 - 实现

```rust
// infrastructure/crypto/bcrypt_jwt_adapter.rs
use crate::domain::user::services::{PasswordHasher, TokenGenerator};
use uuid::Uuid;
use crate::domain::shared::errors::{DomainError, Result};

/// Bcrypt + JWT 实现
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

impl TokenGenerator for BcryptJwtAdapter {
    fn generate(&self, user_id: &Uuid) -> Result<String> {
        // JWT 生成实现...
    }
}
```

### Application 层 - 用例修改

```rust
// application/user/register_user.rs
use crate::domain::user::services::PasswordHasher;

pub struct RegisterUserUseCase<R: UserRepository, H: PasswordHasher> {
    user_repo: R,
    password_hasher: H,
}

impl<R: UserRepository, H: PasswordHasher> RegisterUserUseCase<R, H> {
    pub fn new(user_repo: R, password_hasher: H) -> Self {
        Self { user_repo, password_hasher }
    }

    pub async fn execute(&self, cmd: RegisterUserCommand) -> Result<(User, UserEvent)> {
        // 使用 self.password_hasher.hash(&cmd.password)
    }
}
```

```rust
// application/user/login_user.rs
use crate::domain::user::services::{PasswordHasher, TokenGenerator};

pub struct LoginUserUseCase<R: UserRepository, H: PasswordHasher, T: TokenGenerator> {
    user_repo: R,
    password_hasher: H,
    token_generator: T,
}
```

## 依赖关系图

```
┌──────────────────────────────────────┐
│ domain/user/services                  │
│ - PasswordHasher trait               │
│ - TokenGenerator trait               │
└──────────────────────────────────────┘
           ↑
┌──────────────────────────────────────┐
│ application/user                      │
│ - RegisterUserUseCase<H: PasswordHasher>     │
│ - LoginUserUseCase<H, T>             │
└──────────────────────────────────────┘
           ↑
┌──────────────────────────────────────┐
│ infrastructure/crypto                 │
│ - BcryptJwtAdapter                   │
│   implements PasswordHasher          │
│   implements TokenGenerator          │
└──────────────────────────────────────┘
```

## 迁移步骤

1. 创建 `domain/user/services/` 目录
2. 创建 `password_hasher.rs` 定义 traits
3. 更新 `domain/user/mod.rs` 导出 services
4. 创建 `infrastructure/crypto/` 目录
5. 创建 `bcrypt_jwt_adapter.rs` 实现
6. 更新 `infrastructure/mod.rs` 导出 crypto
7. 修改 `register_user.rs` 使用泛型参数
8. 修改 `login_user.rs` 使用泛型参数
9. 删除 `application/user/password.rs`
10. 更新 `application/user/mod.rs`

## 验证清单

- [ ] Domain 层不依赖 bcrypt/jsonwebtoken
- [ ] Application 层只依赖 traits
- [ ] Infrastructure 层实现 traits
- [ ] 编译通过
- [ ] 测试通过
