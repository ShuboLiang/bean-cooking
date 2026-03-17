# JWT Authentication Middleware

This document describes the JWT authentication implementation for the Bean Cooking application.

## Overview

The JWT authentication system provides secure API endpoint protection using JSON Web Tokens (JWT). The implementation follows clean architecture principles with proper separation of concerns.

## Architecture

### Components

1. **JWT Configuration** (`src/infrastructure/config/jwt.rs`)
   - Manages JWT secret and expiration settings
   - Loads configuration from environment variables
   - Validates secret length for security

2. **Authentication Middleware** (`src/infrastructure/http/auth_middleware.rs`)
   - JWT token generation and validation
   - Axum middleware for request authentication
   - User ID extractor for authenticated endpoints

## Configuration

### Environment Variables

Set the following environment variables:

```bash
# Required: JWT secret key (minimum 32 characters)
JWT_SECRET=your_super_secret_key_at_least_32_chars_long

# Optional: Token expiration in hours (default: 24)
JWT_EXPIRATION_HOURS=24
```

### Security Requirements

- `JWT_SECRET` must be at least 32 characters long
- Use a strong, randomly generated secret in production
- Never commit the secret to version control
- Use different secrets for development and production

## Usage

### Setting Up Authentication State

```rust
use bean_cooking::infrastructure::http::{AuthState, jwt_auth_middleware};
use bean_cooking::infrastructure::config::JwtConfig;

// Load configuration
let jwt_config = JwtConfig::from_env()?;

// Create authentication state
let auth_state = AuthState::new(jwt_config);

// Apply middleware to routes
let app = Router::new()
    .route("/protected", get(protected_handler))
    .layer(axum::middleware::from_fn_with_state(
        auth_state.clone(),
        jwt_auth_middleware,
    ))
    .with_state(auth_state);
```

### Generating Tokens

```rust
use bean_cooking::infrastructure::http::AuthState;

let auth_state = AuthState::new(jwt_config);
let user_id = "user_123";

// Generate token
let token = auth_state.generate_token(user_id)?;
```

### Protecting Routes

```rust
use axum::{extract::State, Json};
use bean_cooking::infrastructure::http::AuthenticatedUserId;

async fn protected_handler(
    AuthenticatedUserId(user_id): AuthenticatedUserId,
) -> Json<&'static str> {
    Json("Hello, authenticated user!")
}
```

### Making Authenticated Requests

```bash
curl -X GET http://localhost:3000/protected \
  -H "Authorization: Bearer YOUR_JWT_TOKEN"
```

## Token Structure

### Claims

The JWT contains the following claims:

```rust
pub struct Claims {
    pub sub: String,  // User ID (subject)
    pub exp: usize,   // Expiration time (Unix timestamp)
    pub iat: usize,   // Issued at (Unix timestamp)
}
```

### Example Token

```
eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.
eyJzdWIiOiJ1c2VyXzEyMyIsImV4cCI6MTcxMDc5MjAwMCwiaWF0IjoxNzEwNzA1NjAwfQ.
SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c
```

## Error Handling

The middleware returns `401 Unauthorized` for:

- Missing `Authorization` header
- Invalid token format (not `Bearer <token>`)
- Expired tokens
- Invalid/tampered tokens
- Tokens signed with wrong secret

## Testing

### Running Tests

```bash
# Run all authentication tests
cargo test infrastructure::

# Run JWT config tests
cargo test infrastructure::config::jwt::

# Run middleware tests
cargo test infrastructure::http::auth_middleware::
```

### Test Coverage

The test suite covers:

- ✅ Token generation and validation
- ✅ Invalid token detection
- ✅ Expired token handling
- ✅ Tampered token detection
- ✅ Configuration validation
- ✅ Error formatting

## Security Best Practices

1. **Secret Management**
   - Use environment variables for secrets
   - Rotate secrets periodically
   - Use strong, random secrets (32+ characters)

2. **Token Expiration**
   - Set appropriate expiration times
   - Implement refresh token mechanism
   - Store tokens securely (httpOnly cookies)

3. **HTTPS Only**
   - Always use HTTPS in production
   - Tokens can be intercepted over HTTP

4. **Token Storage**
   - Store tokens securely on the client
   - Consider httpOnly cookies for XSS protection
   - Implement proper logout mechanisms

## Development vs Production

### Development

```rust
// For testing only
let config = JwtConfig::for_testing();
```

### Production

```rust
// Load from environment
let config = JwtConfig::from_env()?;
```

## Troubleshooting

### Common Issues

1. **"JWT_SECRET not set"**
   - Ensure the environment variable is set
   - Check your `.env` file

2. **"Token expired"**
   - Generate a new token
   - Check `JWT_EXPIRATION_HOURS` setting

3. **"Invalid token"**
   - Verify token format: `Bearer <token>`
   - Check JWT_SECRET matches between generation and validation

## Files Modified/Created

- ✅ `src/infrastructure/config/jwt.rs` - JWT configuration
- ✅ `src/infrastructure/config/mod.rs` - Export JWT config
- ✅ `src/infrastructure/http/auth_middleware.rs` - Authentication middleware
- ✅ `src/infrastructure/http/mod.rs` - HTTP module exports
- ✅ `src/infrastructure/mod.rs` - Export HTTP module

## Next Steps

- Implement refresh token mechanism
- Add token blacklist for logout
- Create authentication endpoints (login/register)
- Add rate limiting for authentication attempts
- Implement role-based access control (RBAC)
