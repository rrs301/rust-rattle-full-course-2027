// Chapter 2: Variables, mutability and basic types
//
// A small price calculation that shows the most common Rust types.
//
// Run it: cargo run
//
// Practice: Declare an immutable variable named discount_rate of type f64 set to 0.15, apply
// it to the total price in src/main.rs, and print the discounted total formatted to two
// decimal places.

fn main() {
    // Variables cannot change unless you write "mut". i32 is a whole number.
    let mut item_count: i32 = 5;
    println!("Initial items: {}", item_count);

    // This is allowed only because item_count is "mut".
    item_count = 12;
    println!("Updated items: {}", item_count);

    // f64 is a number with a decimal point.
    let unit_price: f64 = 19.99;
    let tax_rate: f64 = 0.08;
    // We do not use tax_rate yet. This line stops the "unused variable" warning.
    let _ = tax_rate;
    // Rust never mixes number types by itself, so "as f64" converts the whole number first.
    let total_price: f64 = item_count as f64 * unit_price;

    // bool is true or false.
    let is_in_stock: bool = true;
    // char is one single character, written in single quotes.
    let currency_symbol: char = '$';

    println!("Unit price: {}{}", currency_symbol, unit_price);
    // {:.2} prints the number with two digits after the point.
    println!("Total price: {}{:.2}", currency_symbol, total_price);
    println!("In stock: {}", is_in_stock);
}
