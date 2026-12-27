// Chapter 1: Cargo setup and your first Rust program
//
// The smallest complete Rust program: it prints two lines.
//
// Run it: cargo run
//
// Practice: Add a third println! statement inside src/main.rs that prints your name and
// today's date, then run cargo check followed by cargo run to verify the output.

// Every Rust program starts in the function called main.
fn main() {
    // println! prints one line of text. The ! means it is a macro, not a normal function.
    println!("Welcome to Rust 2027!");
    println!("Ready to build five real-world projects.");
}
