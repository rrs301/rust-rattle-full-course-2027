// Chapter 4: PROJECT 1 - Password generator
//
// You choose a length, and the program makes a random password.
//
// Run it: cargo run (then type a length, such as 20)
//
// Practice: Modify src/main.rs so the user is asked whether to include special symbols with a
// 'y' or 'n' prompt, and select from either the full character slice or an alphanumeric-only
// slice based on their answer.

use rand::Rng;
use std::io::{self, Write};

// All characters a password can use. b"..." stores the text as bytes, so we can pick one by
// its position.
const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()";

fn main() {
    // print! does not start a new line, so the answer is typed next to the question.
    print!("Enter password length: ");
    // Show the question right away. Without this it can stay hidden until later.
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    // usize is the number type for sizes and positions. The program stops here if the text is
    // not a number.
    let length: usize = input.trim().parse().expect("Invalid length");

    // The random number generator.
    let mut rng = rand::thread_rng();
    let mut password = String::new();
    // Repeat once per character. "_" means we do not need the counter.
    for _ in 0..length {
        // Pick a random position in CHARSET.
        let idx = rng.gen_range(0..CHARSET.len());
        // Turn that byte into a character and add it to the end.
        password.push(CHARSET[idx] as char);
    }

    println!("{}", password);
}
