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
