use crate::domain::shared::errors::{DomainError, Result};

/// 验证字符串名称不为空
///
/// # 参数
/// - `name`: 要验证的名称
/// - `entity_type`: 实体类型名称（用于错误消息）
///
/// # 返回
/// - `Ok(())`: 验证通过
/// - `Err(DomainError::Validation)`: 名称无效
///
/// # 示例
/// ```ignore
/// validate_name_not_empty("番茄", "食材")?;
/// validate_name_not_empty("", "食材")?; // 返回错误
/// ```
pub fn validate_name_not_empty(name: &str, entity_type: &str) -> Result<()> {
    if name.trim().is_empty() {
        return Err(DomainError::Validation(
            format!("{}名称不能为空", entity_type)
        ));
    }
    Ok(())
}

/// 验证字符串长度在指定范围内
///
/// # 参数
/// - `value`: 要验证的字符串
/// - `min`: 最小长度
/// - `max`: 最大长度
/// - `field_name`: 字段名称（用于错误消息）
pub fn validate_length(value: &str, min: usize, max: usize, field_name: &str) -> Result<()> {
    let len = value.trim().len();
    if len < min {
        return Err(DomainError::Validation(
            format!("{}长度不能少于{}个字符", field_name, min)
        ));
    }
    if len > max {
        return Err(DomainError::Validation(
            format!("{}长度不能超过{}个字符", field_name, max)
        ));
    }
    Ok(())
}

/// 验证数值在指定范围内
///
/// # 参数
/// - `value`: 要验证的数值
/// - `min`: 最小值（包含）
/// - `max`: 最大值（包含）
/// - `field_name`: 字段名称（用于错误消息）
pub fn validate_range<T>(value: T, min: T, max: T, field_name: &str) -> Result<()>
where
    T: PartialOrd + std::fmt::Display,
{
    if value < min {
        return Err(DomainError::Validation(
            format!("{}不能小于{}", field_name, min)
        ));
    }
    if value > max {
        return Err(DomainError::Validation(
            format!("{}不能大于{}", field_name, max)
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_name_not_empty_valid() {
        assert!(validate_name_not_empty("番茄", "食材").is_ok());
        assert!(validate_name_not_empty("  有效名称  ", "食材").is_ok());
    }

    #[test]
    fn test_validate_name_not_empty_invalid() {
        assert!(validate_name_not_empty("", "食材").is_err());
        assert!(validate_name_not_empty("   ", "食材").is_err());
    }

    #[test]
    fn test_validate_length_valid() {
        assert!(validate_length("abc", 1, 10, "测试").is_ok());
        assert!(validate_length("abc", 3, 10, "测试").is_ok());
        assert!(validate_length("abc", 1, 3, "测试").is_ok());
    }

    #[test]
    fn test_validate_length_invalid() {
        assert!(validate_length("ab", 3, 10, "测试").is_err());
        assert!(validate_length("abcdefghijk", 1, 10, "测试").is_err());
    }

    #[test]
    fn test_validate_range_valid() {
        assert!(validate_range(5, 1, 10, "测试").is_ok());
        assert!(validate_range(1, 1, 10, "测试").is_ok());
        assert!(validate_range(10, 1, 10, "测试").is_ok());
    }

    #[test]
    fn test_validate_range_invalid() {
        assert!(validate_range(0, 1, 10, "测试").is_err());
        assert!(validate_range(11, 1, 10, "测试").is_err());
    }
}
