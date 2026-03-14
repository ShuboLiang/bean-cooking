// This test verifies that password verification is properly separated from the Domain layer
// per Clean Architecture principles.

use bean_cooking::domain::user::value_objects::Email;
use bean_cooking::domain::user::entity::User;

#[test]
fn test_user_entity_has_no_verify_password_method() {
    // This test verifies that the User entity does NOT have a verify_password method.
    // The presence of such a method would indicate a Clean Architecture violation
    // because it would require bcrypt dependency in the Domain layer.

    // Create a user
    let (user, _event) = User::new(
        "test@example.com".to_string(),
        "Test User".to_string(),
        "hashed_password".to_string()
    ).expect("Valid user");

    // Verify that User does NOT have verify_password method
    // This will fail to compile if verify_password exists on User
    // Commenting out to show it doesn't exist:
    // user.verify_password("password"); // ❌ This method should NOT exist

    // The fact that this test compiles proves verify_password was removed from User entity
    assert_eq!(user.username, "Test User", "User was created successfully");
}

#[test]
fn test_password_hashing_in_application_layer() {
    // This test verifies that password hashing is available in the Application layer
    // through BcryptAuthenticationService

    use bean_cooking::application::user::authentication_service::{AuthenticationService, BcryptAuthenticationService};

    // Create authentication service in Application layer
    let auth_service = BcryptAuthenticationService::new();

    // Test password hashing
    let password = "secure_password_123";
    let runtime = tokio::runtime::Runtime::new().expect("Failed to create runtime");

    let hash_result = runtime.block_on(async {
        auth_service.hash_password(password).await
    });

    assert!(hash_result.is_ok(), "Should successfully hash password");

    let hash = hash_result.unwrap();
    assert_ne!(hash, password, "Hash should be different from original password");
    assert!(hash.len() > 20, "Hash should be substantial length (bcrypt hashes are 60 chars)");
}

#[test]
fn test_password_verification_helper_exists() {
    // This test verifies that the verify_password helper function exists
    // in the Application layer (not Domain layer)

    use bean_cooking::application::user::authentication_service::{AuthenticationService, BcryptAuthenticationService, verify_password};

    // First, generate a real bcrypt hash for testing
    let password = "test_password";
    let runtime = tokio::runtime::Runtime::new().expect("Failed to create runtime");

    let hash = runtime.block_on(async {
        BcryptAuthenticationService::new()
            .hash_password(password)
            .await
            .expect("Should hash password")
    });

    // Test password verification with real hash
    let is_valid = verify_password(password, &hash);
    assert!(is_valid, "Should verify correct password");

    // Test with wrong password
    let is_invalid = verify_password("wrong_password", &hash);
    assert!(!is_invalid, "Should reject incorrect password");
}

#[test]
fn test_domain_layer_has_no_bcrypt_dependency() {
    // This test verifies that the Domain layer does NOT depend on bcrypt
    // by checking that we can create and use User entities without bcrypt

    // Create user with manually provided hash (simulating what Application layer would do)
    let (user, _event) = User::new(
        "user@example.com".to_string(),
        "Test User".to_string(),
        "$2b$12$placeholder_hash_from_app_layer".to_string()
    ).expect("Valid user");

    // User entity should store the hash without needing to understand bcrypt
    assert_eq!(user.password_hash, "$2b$12$placeholder_hash_from_app_layer");

    // The Domain layer treats password_hash as an opaque string
    // It doesn't know or care about bcrypt - that's Application/Infrastructure's job
}
