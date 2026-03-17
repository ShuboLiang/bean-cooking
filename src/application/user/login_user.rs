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
