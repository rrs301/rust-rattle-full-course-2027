// Chapter 3: Control flow and terminal input
//
// Asks for a number from 1 to 100, keeps asking until it is valid, then counts down.
//
// Run it: cargo run (try: Enter, abc, 150, then 3)
//
// Practice: Modify the countdown in src/main.rs so that the while loop increments upwards from
// 1 to the validated number, printing only even numbers using the remainder operator (count %
// 2 == 0).

use std::io;

fn main() {
    // "loop" repeats forever, until "break". The value after "break" becomes the value of
    // number.
    let number: i32 = loop {
        println!("Enter a number between 1 and 100:");
        // read_line adds the typed text to this String.
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        // trim removes the Enter key and any spaces around the text.
        let cleaned = input.trim();
        // parse tries to turn the text into a number. It can fail, so we handle both cases.
        let number: i32 = match cleaned.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Not a valid number. Try again.");
                // Go back to the start of the loop and ask again.
                continue;
            }
        };
        // || means "or".
        if number < 1 || number > 100 {
            println!("Out of bounds! Must be 1-100.");
        } else {
            println!("Accepted number: {}", number);
            // A good number: leave the loop and hand the number out.
            break number;
        }
    };
    // A copy we can change, so number itself stays the same.
    let mut countdown = number;
    // "while" repeats as long as the condition is true.
    while countdown > 0 {
        println!("Countdown: {}", countdown);
        countdown -= 1;
    }
    println!("Complete!");
}
