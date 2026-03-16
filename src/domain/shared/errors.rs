use thiserror::Error;

/// Domain-level error types
///
/// This enum represents all possible error conditions that can occur
/// within the domain layer. Each variant corresponds to a specific
/// category of error with semantic meaning.
///
/// # Authorization vs Authentication
///
/// - Use `Unauthorized` when authentication credentials are missing or invalid
/// - Use `Forbidden` when credentials are valid but insufficient for the requested operation
#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Already exists: {0}")]
    AlreadyExists(String),

    #[error("Unauthorized access")]
    Unauthorized,

    /// Authorization error - user lacks permission to access this resource
    /// Distinguished from `Unauthorized` which indicates missing authentication
    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Database error - for wrapping database-related failures
    #[error("Database error: {0}")]
    Database(String),
}

pub type Result<T> = std::result::Result<T, DomainError>;
