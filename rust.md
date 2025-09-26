# Rust Project Setup and Design Decisions

## Project Overview
This is a simple "Hello World" Rust project enhanced with validation logic to demonstrate proper unit testing practices following CLAUDE.md standards adapted for Rust.

## Key Design Decisions

### 1. Error Handling Strategy
**Decision**: Used `Result<T, E>` with custom enum for structured error handling
**Reason**: Follows CLAUDE.md preference for functional constructs (`Either`, `Optional`) over exceptions
**Java Equivalent**: Would use `Either<GreetingError, String>` or custom validation with exceptions

```rust
pub enum GreetingError {
    EmptyName,
    NameTooLong,
    InvalidCharacters,
}
```

### 2. Dependency Injection Pattern
**Decision**: Constructor injection through `new()` and `with_prefix()` methods
**Reason**: Aligns with CLAUDE.md requirement for dependency injection and avoiding static accessors
**Java Equivalent**: Spring `@Component` with constructor injection

```rust
impl GreetingService {
    pub fn new() -> Self { /* default config */ }
    pub fn with_prefix(prefix: &str) -> Self { /* custom config */ }
}
```

### 3. Immutable Structure Design
**Decision**: All fields are private, service is immutable after construction
**Reason**: Follows CLAUDE.md preference for immutable structures where practical
**Java Equivalent**: `final` fields with builder pattern

### 4. Module Organization
**Decision**: Separated greeting logic into its own module (`src/greeting.rs`)
**Reason**: Follows composition over inheritance and keeps code focused and testable
**Java Equivalent**: Separate `GreetingService` class in its own package

## Testing Architecture (Following CLAUDE.md Standards)

### Test Organization Approaches

**Decision**: Used both inline and separate test files to demonstrate Rust flexibility
**Reason**: Addresses the Java antipattern concern while showing Rust conventions

#### Inline Tests (`src/greeting.rs`)
- **Purpose**: Minimal smoke tests and private function testing
- **Content**: Basic functionality verification and essential edge cases
- **Rust Standard**: Common practice for testing private methods and core logic
- **Java Equivalent**: Would be considered an antipattern

#### Separate Test Files (`tests/` directory)
- **Unit Tests** (`tests/greeting_unit_tests.rs`): Comprehensive behavior testing
- **Integration Tests** (`tests/greeting_integration_tests.rs`): End-to-end workflows
- **Rust Standard**: Recommended for extensive test suites
- **Java Equivalent**: Standard practice with separate test source trees

### Test Structure (Both Locations)
- **Nested modules**: `when_greeting_valid_names`, `when_greeting_invalid_names`, `with_boundary_values`
- **Clear naming**: `should_return_greeting_with_default_prefix`, `should_return_error_for_empty_name`
- **Self-contained**: Each test creates its own service instance
- **Focused**: Tests single behavior per method

### Why Rust Differs from Java

| Aspect | Java | Rust | Reason |
|--------|------|------|--------|
| **Compilation** | Tests compile with production code | `#[cfg(test)]` excludes from release builds | Rust compiler optimization |
| **Access** | Separate packages limit access | Same module can test private functions | Rust module system |
| **Convention** | Always separate | Inline for unit, separate for integration | Community standard |
| **Performance** | N/A | Zero runtime cost for inline tests | Compile-time feature gates |

### Test Categories
1. **Happy Path Tests**: Valid names with various formats
2. **Sad Path Tests**: Invalid inputs (empty, too long, special characters)
3. **Boundary Tests**: Edge cases like maximum length names
4. **Integration Tests**: Cross-module workflows

### Error Testing Strategy
**Decision**: Test specific error variants with `assert_eq!(result, Err(GreetingError::EmptyName))`
**Reason**: Follows CLAUDE.md requirement for structured enums over strings as error types
**Java Equivalent**: Would test specific exception types and messages

## Rust-Specific Adaptations

### From Java Spring Boot → Rust Cargo
- **Configuration**: `Cargo.toml` instead of `pom.xml` or `build.gradle`
- **Dependency Management**: Cargo handles dependencies automatically
- **Testing**: Built-in `#[cfg(test)]` and `#[test]` instead of JUnit annotations

### Error Handling Evolution
- **Java**: Exceptions with try-catch blocks
- **Rust**: `Result<T, E>` with `match` or `?` operator for propagation

### Memory Management
- **Java**: Garbage collection
- **Rust**: Ownership system eliminates need for manual memory management

## Project Structure
```
├── Cargo.toml                           # Project metadata and dependencies
├── src/
│   ├── lib.rs                          # Library root (exposes modules for testing)
│   ├── main.rs                         # Application entry point
│   └── greeting.rs                     # Business logic with minimal inline tests
├── tests/
│   ├── greeting_unit_tests.rs          # Comprehensive unit tests (separate from implementation)
│   └── greeting_integration_tests.rs   # Integration/end-to-end tests
└── rust.md                            # This documentation
```

### Test File Organization Strategy

**Follows CLAUDE.md principle**: "Drive non-determinism to the edges" by separating test concerns:

1. **Inline tests** (`src/greeting.rs`): Test private functions and core logic paths
2. **Unit tests** (`tests/greeting_unit_tests.rs`): Test public API comprehensively
3. **Integration tests** (`tests/greeting_integration_tests.rs`): Test cross-module workflows

This hybrid approach respects both Rust conventions and Java-style separation concerns.

## Running the Project
```bash
# Run the application
cargo run

# Run tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Check code formatting
cargo fmt --check

# Run linter
cargo clippy
```

## Future Enhancements
Following CLAUDE.md principles, future additions should:
1. Maintain immutable structures
2. Use dependency injection for external dependencies (file I/O, time, etc.)
3. Keep tests under 10ms by avoiding I/O operations
4. Use builders for complex test data creation
5. Stub external dependencies rather than mocking frameworks