use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::user::entity::User;
use crate::domain::shared::errors::{DomainError, Result};
use crate::domain::user::repository::UserRepository;

/// 用户认证服务
#[async_trait]
pub trait AuthenticationService: Send + Sync {
    async fn register(&self, email: &str, username: &str, password: &str) -> Result<User>;
    async fn login(&self, email: &str, password: &str) -> Result<(User, String)>;
    fn hash_password(&self, password: &str) -> Result<String>;
}

/// 基于 Bcrypt 的认证服务实现
pub struct BcryptAuthenticationService<R: UserRepository> {
    user_repo: R,
    jwt_secret: String,
}

impl<R: UserRepository> BcryptAuthenticationService<R> {
    pub fn new(user_repo: R, jwt_secret: String) -> Self {
        Self {
            user_repo,
            jwt_secret,
        }
    }

    fn verify_password(&self, password: &str, hash: &str) -> bool {
        bcrypt::verify(password, hash).unwrap_or(false)
    }

    fn generate_jwt_token(&self, user_id: &Uuid) -> Result<String> {
        // 简化的 JWT token 生成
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
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        ).map_err(|e| DomainError::Validation(format!("生成 token 失败: {}", e)))
    }
}

#[async_trait]
impl<R: UserRepository + Send + Sync> AuthenticationService for BcryptAuthenticationService<R> {
    async fn register(&self, email: &str, username: &str, password: &str) -> Result<User> {
        // 验证输入
        if email.is_empty() || !email.contains('@') {
            return Err(DomainError::Validation("邮箱格式不正确".to_string()));
        }
        if username.len() < 3 || username.len() > 20 {
            return Err(DomainError::Validation("用户名长度必须在 3-20 个字符之间".to_string()));
        }
        if password.len() < 6 {
            return Err(DomainError::Validation("密码长度至少需要 6 个字符".to_string()));
        }

        // 检查邮箱和用户名是否已存在
        if self.user_repo.exists_by_email(email).await? {
            return Err(DomainError::AlreadyExists("邮箱已被使用".to_string()));
        }
        if self.user_repo.exists_by_username(username).await? {
            return Err(DomainError::AlreadyExists("用户名已被使用".to_string()));
        }

        // 创建用户
        let password_hash = self.hash_password(password)?;
        let (user, _event) = User::new(
            email.to_string(),
            username.to_string(),
            password_hash,
        )?;

        // 保存用户
        self.user_repo.save(&user).await?;

        Ok(user)
    }

    async fn login(&self, email: &str, password: &str) -> Result<(User, String)> {
        // 查找用户
        let user = self.user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(|| DomainError::NotFound("用户不存在".to_string()))?;

        // 验证密码
        if !self.verify_password(password, &user.password_hash) {
            return Err(DomainError::Unauthorized);
        }

        // 生成 JWT token
        let token = self.generate_jwt_token(&user.id)?;

        Ok((user, token))
    }

    fn hash_password(&self, password: &str) -> Result<String> {
        bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .map_err(|e| DomainError::Validation(format!("密码哈希失败: {}", e)))
    }
}
