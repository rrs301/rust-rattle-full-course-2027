// Chapter 5: Ownership and moves
//
// Every value has one owner. This shows when a value is copied, moved or cloned.
//
// Run it: cargo run (then try to print s1 after the move, and read the error)
//
// Practice: Write a function named print_and_return that takes ownership of a String, prints
// it, and returns the String back so main can reassign ownership and use it again without
// calling clone.

// This function takes the String itself, so it becomes the new owner. The String is freed when
// the function ends.
fn take_ownership(text: String) {
    println!("Received: {text}");
}
fn main() {
    let x = 42;
    // Simple values such as numbers are copied, so x and y both work.
    let y = x;
    println!("x is {x}, y is {y}");

    let s1 = String::from("Rust");
    // A String is moved, not copied. From here on, s2 is the owner and s1 cannot be used.
    let s2 = s1;
    println!("s2 is {s2}");
    // The String moves into the function. Using s2 after this line would not compile.
    take_ownership(s2);

    let original = String::from("Rattle");
    // clone makes a full second copy, so both can be used.
    let copy = original.clone();
    println!("original: {original}, copy: {copy}");
}
