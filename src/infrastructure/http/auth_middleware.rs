use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::infrastructure::config::JwtConfig;

/// JWT Claims structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (user_id)
    pub sub: String,
    /// Expiration time (Unix timestamp)
    pub exp: usize,
    /// Issued at (Unix timestamp)
    pub iat: usize,
}

/// Authentication error types
#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    InvalidTokenFormat,
    TokenExpired,
    TokenInvalid(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::MissingToken => write!(f, "Missing authentication token"),
            AuthError::InvalidTokenFormat => write!(f, "Invalid token format"),
            AuthError::TokenExpired => write!(f, "Token expired"),
            AuthError::TokenInvalid(msg) => write!(f, "Invalid token: {}", msg),
        }
    }
}

/// JWT authentication state
#[derive(Clone)]
pub struct AuthState {
    pub config: Arc<JwtConfig>,
}

impl AuthState {
    pub fn new(config: JwtConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }

    /// Generate a JWT token for a user
    pub fn generate_token(&self, user_id: &str) -> Result<String, AuthError> {
        let now = chrono::Utc::now().timestamp() as usize;
        let expiration = now + self.config.expiration.as_secs() as usize;

        let claims = Claims {
            sub: user_id.to_string(),
            exp: expiration,
            iat: now,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.config.secret.as_ref()),
        )
        .map_err(|e| AuthError::TokenInvalid(e.to_string()))
    }

    /// Validate a JWT token and return the claims
    pub fn validate_token(&self, token: &str) -> Result<Claims, AuthError> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.config.secret.as_ref()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|err| match err.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
            _ => AuthError::TokenInvalid(err.to_string()),
        })
    }
}

/// JWT authentication middleware
pub async fn jwt_auth_middleware(
    State(state): State<AuthState>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract Authorization header
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok());

    let token = match auth_header {
        Some(header) => {
            if let Some(token) = header.strip_prefix("Bearer ") {
                token
            } else {
                return Err(StatusCode::UNAUTHORIZED);
            }
        }
        None => return Err(StatusCode::UNAUTHORIZED),
    };

    // Validate token
    let claims = match state.validate_token(token) {
        Ok(claims) => claims,
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };

    // Add user_id to request extensions
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

/// Extractor for authenticated user ID
pub struct AuthenticatedUserId(pub String);

#[axum::async_trait]
impl<S> axum::extract::FromRequestParts<S> for AuthenticatedUserId
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Claims>()
            .map(|claims| AuthenticatedUserId(claims.sub.clone()))
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_auth_state() -> AuthState {
        AuthState::new(JwtConfig::for_testing())
    }

    #[test]
    fn test_generate_and_validate_token() {
        let state = create_test_auth_state();
        let user_id = "user123";

        let token = state.generate_token(user_id).unwrap();
        let claims = state.validate_token(&token).unwrap();

        assert_eq!(claims.sub, user_id);
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn test_validate_token_invalid() {
        let state = create_test_auth_state();
        let result = state.validate_token("invalid_token");
        assert!(matches!(result, Err(AuthError::TokenInvalid(_))));
    }

    #[test]
    fn test_validate_token_expired() {
        let state = create_test_auth_state();

        // Create an expired token
        let now = chrono::Utc::now().timestamp() as usize;
        let claims = Claims {
            sub: "user123".to_string(),
            exp: now - 3600, // Expired 1 hour ago
            iat: now - 7200,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(state.config.secret.as_ref()),
        )
        .unwrap();

        let result = state.validate_token(&token);
        assert!(matches!(result, Err(AuthError::TokenExpired)));
    }

    #[test]
    fn test_validate_token_tampered() {
        let state = create_test_auth_state();
        let valid_token = state.generate_token("user123").unwrap();

        // Tamper with the token
        let mut tampered_token = valid_token.clone();
        tampered_token.pop();
        tampered_token.push('X');

        let result = state.validate_token(&tampered_token);
        assert!(matches!(result, Err(AuthError::TokenInvalid(_))));
    }

    #[test]
    fn test_auth_error_display() {
        assert_eq!(
            format!("{}", AuthError::MissingToken),
            "Missing authentication token"
        );
        assert_eq!(
            format!("{}", AuthError::InvalidTokenFormat),
            "Invalid token format"
        );
        assert_eq!(format!("{}", AuthError::TokenExpired), "Token expired");
        assert_eq!(
            format!("{}", AuthError::TokenInvalid("test error".to_string())),
            "Invalid token: test error"
        );
    }

    // Note: Middleware integration tests are better suited for end-to-end testing
    // The unit tests above cover the core functionality:
    // - Token generation and validation
    // - Error handling for invalid/expired tokens
    // - Claims extraction and verification
}
