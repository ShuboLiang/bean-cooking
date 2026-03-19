/// 错误消息常量模块
///
/// 提供统一的错误消息常量，避免硬编码字符串散落在代码中

/// 食材相关错误消息
pub mod ingredient {
    /// 食材不存在
    pub const NOT_FOUND: &str = "食材不存在";

    /// 食材已存在模板（使用 format! 填充名称）
    pub const ALREADY_EXISTS_TEMPLATE: &str = "食材 '{}' 已存在";

    /// 无权修改此食材
    pub const FORBIDDEN_UPDATE: &str = "无权修改此食材";

    /// 无权删除此食材
    pub const FORBIDDEN_DELETE: &str = "无权删除此食材";

    /// 无权查看此食材
    pub const FORBIDDEN_VIEW: &str = "无权查看此食材";

    /// 食材名称不能为空
    pub const NAME_EMPTY: &str = "食材名称不能为空";

    /// 构建已存在错误消息
    pub fn already_exists(name: &str) -> String {
        format!(ALREADY_EXISTS_TEMPLATE, name)
    }
}

/// 菜谱相关错误消息
pub mod recipe {
    /// 菜谱不存在
    pub const NOT_FOUND: &str = "菜谱不存在";

    /// 菜谱已存在模板
    pub const ALREADY_EXISTS_TEMPLATE: &str = "菜谱 '{}' 已存在";

    /// 无权修改此菜谱
    pub const FORBIDDEN_UPDATE: &str = "无权修改此菜谱";

    /// 无权删除此菜谱
    pub const FORBIDDEN_DELETE: &str = "无权删除此菜谱";

    /// 菜谱名称不能为空
    pub const NAME_EMPTY: &str = "菜谱名称不能为空";

    pub fn already_exists(name: &str) -> String {
        format!(ALREADY_EXISTS_TEMPLATE, name)
    }
}

/// 用户相关错误消息
pub mod user {
    /// 用户不存在
    pub const NOT_FOUND: &str = "用户不存在";

    /// 邮箱已被使用
    pub const EMAIL_ALREADY_EXISTS: &str = "邮箱已被使用";

    /// 用户名已被使用
    pub const USERNAME_ALREADY_EXISTS: &str = "用户名已被使用";

    /// 密码错误
    pub const INVALID_PASSWORD: &str = "密码错误";

    /// 用户名或密码错误
    pub const INVALID_CREDENTIALS: &str = "用户名或密码错误";
}

/// 通用错误消息
pub mod common {
    /// 未找到资源
    pub const NOT_FOUND: &str = "资源不存在";

    /// 无权限访问
    pub const FORBIDDEN: &str = "无权限访问";

    /// 未认证
    pub const UNAUTHORIZED: &str = "未认证";

    /// 无效请求
    pub const BAD_REQUEST: &str = "无效请求";

    /// 内部服务器错误
    pub const INTERNAL_ERROR: &str = "服务器内部错误";
}
