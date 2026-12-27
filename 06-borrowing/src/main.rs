// Chapter 6: Borrowing and references
//
// Lend a value to a function without giving it away.
//
// Run it: cargo run
//
// Practice: Write a function named shout(text: &mut String) that takes a mutable reference and
// converts the string to uppercase in place using text.make_ascii_uppercase(), then call it
// from main and print the result.

// &str only borrows the text to read it. The caller stays the owner. It returns two numbers
// together, called a tuple.
fn analyze_text(text: &str) -> (usize, usize) {
    (text.split_whitespace().count(), text.chars().count())
}

// &mut String borrows the text and is allowed to change it.
fn sanitize_text(text: &mut String) {
    // The * means "the value behind the reference". We replace it with the trimmed text.
    *text = text.trim().to_string();
    text.push('.');
}
fn main() {
    let mut document = String::from("  Rust memory safety is guaranteed  ");

    // &document lends the text. We can still use document afterwards.
    let (words, chars) = analyze_text(&document);
    println!("Words: {words}, Characters: {chars}");
    println!("Original document: '{document}'");

    // &mut document lends it for changing. Only one such loan can exist at a time.
    sanitize_text(&mut document);
    println!("Sanitized document: '{document}'");
}
