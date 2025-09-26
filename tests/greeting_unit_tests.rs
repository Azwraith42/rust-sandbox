use hello_world::greeting::{GreetingService, GreetingError};

#[cfg(test)]
mod unit_tests {
    use super::*;

    mod when_greeting_valid_names {
        use super::*;

        #[test]
        fn should_return_greeting_with_default_prefix() {
            let service = GreetingService::new();

            let result = service.greet("Alice");

            assert_eq!(result, Ok("Hello, Alice!".to_string()));
        }

        #[test]
        fn should_return_greeting_with_custom_prefix() {
            let service = GreetingService::with_prefix("Hi");

            let result = service.greet("Bob");

            assert_eq!(result, Ok("Hi, Bob!".to_string()));
        }

        #[test]
        fn should_handle_names_with_spaces() {
            let service = GreetingService::new();

            let result = service.greet("Mary Jane");

            assert_eq!(result, Ok("Hello, Mary Jane!".to_string()));
        }

        #[test]
        fn should_handle_single_character_names() {
            let service = GreetingService::new();

            let result = service.greet("A");

            assert_eq!(result, Ok("Hello, A!".to_string()));
        }
    }

    mod when_greeting_invalid_names {
        use super::*;

        #[test]
        fn should_return_error_for_empty_name() {
            let service = GreetingService::new();

            let result = service.greet("");

            assert_eq!(result, Err(GreetingError::EmptyName));
        }

        #[test]
        fn should_return_error_for_name_too_long() {
            let service = GreetingService::new();
            let long_name = "a".repeat(51);

            let result = service.greet(&long_name);

            assert_eq!(result, Err(GreetingError::NameTooLong));
        }

        #[test]
        fn should_return_error_for_name_with_numbers() {
            let service = GreetingService::new();

            let result = service.greet("Alice123");

            assert_eq!(result, Err(GreetingError::InvalidCharacters));
        }

        #[test]
        fn should_return_error_for_name_with_special_characters() {
            let service = GreetingService::new();

            let result = service.greet("Alice@domain.com");

            assert_eq!(result, Err(GreetingError::InvalidCharacters));
        }
    }

    mod with_boundary_values {
        use super::*;

        #[test]
        fn should_accept_name_at_max_length() {
            let service = GreetingService::new();
            let max_length_name = "a".repeat(50);

            let result = service.greet(&max_length_name);

            assert!(result.is_ok());
        }
    }
}