use std::env;
use std::time::Duration;

/// JWT configuration
#[derive(Debug, Clone)]
pub struct JwtConfig {
    /// Secret key for signing and verifying JWT tokens
    pub secret: String,
    /// Token expiration duration (default: 24 hours)
    pub expiration: Duration,
}

impl JwtConfig {
    /// Load JWT configuration from environment variables
    ///
    /// Environment variables:
    /// - `JWT_SECRET`: Secret key for JWT (required)
    /// - `JWT_EXPIRATION_HOURS`: Token expiration in hours (optional, default: 24)
    pub fn from_env() -> Result<Self, String> {
        let secret = env::var("JWT_SECRET")
            .map_err(|_| "JWT_SECRET environment variable not set".to_string())?;

        // Validate secret length (should be at least 32 characters for security)
        if secret.len() < 32 {
            return Err(format!(
                "JWT_SECRET must be at least 32 characters long, got {} characters",
                secret.len()
            ));
        }

        let expiration_hours = env::var("JWT_EXPIRATION_HOURS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(24);

        let expiration = Duration::from_secs(expiration_hours * 3600);

        Ok(Self {
            secret,
            expiration,
        })
    }

    /// Create JwtConfig for testing (should only be used in test environment)
    pub fn for_testing() -> Self {
        Self {
            secret: "test_secret_key_that_is_at_least_32_characters_long_for_security".to_string(),
            expiration: Duration::from_secs(3600), // 1 hour
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[test]
    #[serial]
    fn test_jwt_config_from_env_success() {
        // 清除可能存在的环境变量
        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");

        // 设置测试环境变量
        env::set_var("JWT_SECRET", "test_secret_key_that_is_at_least_32_characters_long");
        env::set_var("JWT_EXPIRATION_HOURS", "12");

        // 验证环境变量已设置
        assert_eq!(env::var("JWT_SECRET").unwrap(), "test_secret_key_that_is_at_least_32_characters_long");
        assert_eq!(env::var("JWT_EXPIRATION_HOURS").unwrap(), "12");

        let config = JwtConfig::from_env().unwrap();

        assert_eq!(
            config.secret,
            "test_secret_key_that_is_at_least_32_characters_long"
        );
        assert_eq!(config.expiration, Duration::from_secs(12 * 3600));

        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");
    }

    #[test]
    #[serial]
    fn test_jwt_config_missing_secret() {
        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");

        let result = JwtConfig::from_env();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("JWT_SECRET"));
    }

    #[test]
    #[serial]
    fn test_jwt_config_secret_too_short() {
        // 清除可能存在的环境变量
        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");

        env::set_var("JWT_SECRET", "short");

        let result = JwtConfig::from_env();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("at least 32 characters"));

        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");
    }

    #[test]
    #[serial]
    fn test_jwt_config_default_expiration() {
        // 清除可能存在的环境变量
        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");

        env::set_var("JWT_SECRET", "test_secret_key_that_is_at_least_32_characters_long");

        let config = JwtConfig::from_env().unwrap();
        assert_eq!(config.expiration, Duration::from_secs(24 * 3600));

        env::remove_var("JWT_SECRET");
        env::remove_var("JWT_EXPIRATION_HOURS");
    }

    #[test]
    fn test_jwt_config_for_testing() {
        let config = JwtConfig::for_testing();
        assert_eq!(config.secret.len(), 64);
        assert_eq!(config.expiration, Duration::from_secs(3600));
    }
}
