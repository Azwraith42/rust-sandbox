use std::fmt;

#[derive(Debug, PartialEq)]
pub enum GreetingError {
    EmptyName,
    NameTooLong,
    InvalidCharacters,
}

impl fmt::Display for GreetingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GreetingError::EmptyName => write!(f, "Name cannot be empty"),
            GreetingError::NameTooLong => write!(f, "Name cannot exceed 50 characters"),
            GreetingError::InvalidCharacters => write!(f, "Name contains invalid characters"),
        }
    }
}

impl std::error::Error for GreetingError {}

pub struct GreetingService {
    greeting_prefix: String,
}

impl GreetingService {
    pub fn new() -> Self {
        Self {
            greeting_prefix: "Hello".to_string(),
        }
    }

    pub fn with_prefix(prefix: &str) -> Self {
        Self {
            greeting_prefix: prefix.to_string(),
        }
    }

    pub fn greet(&self, name: &str) -> Result<String, GreetingError> {
        self.validate_name(name)?;
        Ok(format!("{}, {}!", self.greeting_prefix, name))
    }

    fn validate_name(&self, name: &str) -> Result<(), GreetingError> {
        if name.is_empty() {
            return Err(GreetingError::EmptyName);
        }

        if name.len() > 50 {
            return Err(GreetingError::NameTooLong);
        }

        if !name.chars().all(|c| c.is_alphabetic() || c.is_whitespace()) {
            return Err(GreetingError::InvalidCharacters);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_greeting_service() {
        let service = GreetingService::new();
        let result = service.greet("Test");
        assert!(result.is_ok());
    }

    #[test]
    fn should_validate_empty_name() {
        let service = GreetingService::new();
        let result = service.greet("");
        assert_eq!(result, Err(GreetingError::EmptyName));
    }
}