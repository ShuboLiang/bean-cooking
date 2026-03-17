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
