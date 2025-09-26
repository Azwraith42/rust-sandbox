pub mod greeting;

use greeting::GreetingService;

fn main() {
    let service = GreetingService::new();

    match service.greet("Alice") {
        Ok(message) => println!("{}", message),
        Err(e) => eprintln!("Error: {}", e),
    }

    match service.greet("") {
        Ok(message) => println!("{}", message),
        Err(e) => eprintln!("Error: {}", e),
    }
}
