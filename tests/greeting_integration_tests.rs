use hello_world::greeting::{GreetingService, GreetingError};

#[cfg(test)]
mod integration_tests {
    use super::*;

    mod when_using_greeting_service_end_to_end {
        use super::*;

        #[test]
        fn should_handle_complete_workflow_with_valid_input() {
            let service = GreetingService::new();

            let result = service.greet("Integration Test User");

            assert_eq!(result, Ok("Hello, Integration Test User!".to_string()));
        }

        #[test]
        fn should_handle_complete_workflow_with_custom_prefix() {
            let service = GreetingService::with_prefix("Welcome");

            let result = service.greet("New User");

            assert_eq!(result, Ok("Welcome, New User!".to_string()));
        }

        #[test]
        fn should_demonstrate_error_propagation() {
            let service = GreetingService::new();

            let result = service.greet("User@invalid.com");

            assert_eq!(result, Err(GreetingError::InvalidCharacters));
        }
    }
}