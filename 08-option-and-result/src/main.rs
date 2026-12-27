// Chapter 8: Error handling with Option and Result
//
// Handle missing values and errors without crashing.
//
// Run it: cargo run
//
// Practice: Write a function parse_and_multiply(text: &str, multiplier: i32) -> Result<i32,
// String> that parses text into an i32 and multiplies it, returning an Err if the input string
// cannot be parsed into a number.

// Option means "maybe a value": Some(value) or None.
fn find_user_role(id: u32) -> Option<&'static str> {
    if id == 1 {
        Some("Admin")
    }
    else if id == 2 {
        Some("Member")
    } else {
        None
    }
}
// Result means "it worked or it failed": Ok(value) or Err(reason).
fn safe_divide(numerator: f64, denominator: f64) -> Result<f64, String> {
    if denominator == 0.0 {
        Err("Division by zero is not allowed".to_string())
    }
    else {
        Ok(numerator / denominator)
    }
}
// The ? sign means: when this is an error, stop here and return that error.
fn calculate_quota(id: u32, divisor: f64) -> Result<f64, String> {
    // ok_or turns None into an error, so ? can be used on it.
    let _role = find_user_role(id).ok_or("User account not found")?;
    let quota = safe_divide(1000.0, divisor)?;
    Ok(quota)
}
fn main() {
    // match makes us handle both cases, so nothing is forgotten.
    match find_user_role(1) {
        Some(role) => println!("User 1 role: {}", role),
        None => println!("User 1: No role found"),
    }

    match find_user_role(99) {
        Some(role) => println!("User 99 role: {}", role),
        None => println!("User 99: No role found"),
    }

    match safe_divide(100.0, 4.0) {
        Ok(value) => println!("Result 1: {}", value),
        Err(msg) => println!("Error in Result 1: {}", msg),
    }

    // This one fails, and the program goes on without crashing.
    match safe_divide(100.0, 0.0) {
        Ok(value) => println!("Result 2: {}", value),
        Err(msg) => println!("Error in Result 2: {}", msg),
    }

    match calculate_quota(1, 2.0) {
        Ok(quota) => println!("Quota 1: {}", quota),
        Err(err) => println!("Quota 1 error: {}", err),
    }

    // Fails at the first ? because user 99 does not exist.
    match calculate_quota(99, 2.0) {
        Ok(quota) => println!("Quota 2: {}", quota),
        Err(err) => println!("Quota 2 error: {}", err),
    }

    // Fails at the second ? because of the division by zero.
    match calculate_quota(1, 0.0) {
        Ok(quota) => println!("Quota 3: {}", quota),
        Err(err) => println!("Quota 3 error: {}", err),
    }
}
