#[cfg(test)]
mod tests {
    use crate::domain::user::value_objects::Email;
    use crate::domain::shared::errors::DomainError;

    #[test]
    fn test_valid_email_standard_format() {
        let result = Email::new("test@example.com".to_string());
        assert!(result.is_ok(), "Standard email should be valid");
    }

    #[test]
    fn test_valid_email_with_subdomain() {
        let result = Email::new("user@mail.example.com".to_string());
        assert!(result.is_ok(), "Email with subdomain should be valid");
    }

    #[test]
    fn test_valid_email_with_numbers() {
        let result = Email::new("user123@example.com".to_string());
        assert!(result.is_ok(), "Email with numbers should be valid");
    }

    #[test]
    fn test_valid_email_with_plus_sign() {
        let result = Email::new("user+tag@example.com".to_string());
        assert!(result.is_ok(), "Email with plus sign should be valid");
    }

    #[test]
    fn test_valid_email_with_underscore() {
        let result = Email::new("user_name@example.com".to_string());
        assert!(result.is_ok(), "Email with underscore should be valid");
    }

    #[test]
    fn test_valid_email_with_dash() {
        let result = Email::new("user-name@example.com".to_string());
        assert!(result.is_ok(), "Email with dash should be valid");
    }

    #[test]
    fn test_invalid_email_missing_at_symbol() {
        let result = Email::new("invalidemail.com".to_string());
        assert!(result.is_err(), "Email missing @ symbol should be invalid");
    }

    #[test]
    fn test_invalid_email_empty_local_part() {
        let result = Email::new("@example.com".to_string());
        assert!(result.is_err(), "Email with empty local part should be invalid");
    }

    #[test]
    fn test_invalid_email_empty_domain() {
        let result = Email::new("user@".to_string());
        assert!(result.is_err(), "Email with empty domain should be invalid");
    }

    #[test]
    fn test_invalid_email_missing_domain_dot() {
        let result = Email::new("user@example".to_string());
        assert!(result.is_err(), "Email missing domain dot should be invalid");
    }

    #[test]
    fn test_invalid_email_short_tld() {
        let result = Email::new("user@example.c".to_string());
        assert!(result.is_err(), "Email with TLD shorter than 2 chars should be invalid");
    }

    #[test]
    fn test_invalid_email_multiple_at_symbols() {
        let result = Email::new("user@@example.com".to_string());
        assert!(result.is_err(), "Email with multiple @ symbols should be invalid");
    }

    #[test]
    fn test_invalid_email_trailing_dot_in_domain() {
        let result = Email::new("user@example.".to_string());
        assert!(result.is_err(), "Email with trailing dot should be invalid");
    }

    #[test]
    fn test_invalid_email_leading_dot_in_domain() {
        let result = Email::new("user@.example.com".to_string());
        assert!(result.is_err(), "Email with leading dot in domain should be invalid");
    }

    #[test]
    fn test_invalid_email_consecutive_dots_in_domain() {
        let result = Email::new("user@ex..ample.com".to_string());
        assert!(result.is_err(), "Email with consecutive dots should be invalid");
    }

    #[test]
    fn test_empty_email() {
        let result = Email::new("".to_string());
        assert!(result.is_err(), "Empty email should be invalid");
    }

    #[test]
    fn test_invalid_email_whitespace() {
        let result = Email::new("user @example.com".to_string());
        assert!(result.is_err(), "Email with whitespace should be invalid");
    }
}