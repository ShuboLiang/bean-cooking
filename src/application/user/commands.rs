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
