// Chapter 16: A first look at formal verification
//
// This is a library, so there is no main.rs. We run it with tests in normal Rust. You do not
// need to install Rattle.
//
// Run it: cargo test --lib
//
// Practice: In src/safe_math.rs, write safe_add(a: u8, b: u8) -> Option<u8> using checked_add,
// and add an exhaustive test over all u8 pairs verifying that Some(res) equals (a as u16) + (b
// as u16) and None occurs whenever the sum exceeds 255.

// Chapter 16: subtraction that cannot go below zero.
pub mod safe_math;
