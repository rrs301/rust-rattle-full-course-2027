// Chapter 20: Rattle deep dive 3 - when a proof is not enough
//
// This is a library, so there is no main.rs. We run it with tests in normal Rust. You do not
// need to install Rattle.
//
// Run it: cargo test --lib weak_rule and then all tests: cargo test --lib
//
// Practice: Write a deposit function that adds the amount twice. Write a weak rule that it
// passes, and then the full rule that finds the mistake.

// Chapter 16: subtraction that cannot go below zero.
pub mod safe_math;
// Chapter 17: the digital wallet.
pub mod wallet;
// Chapter 18: a function with a written promise.
pub mod contracts;
// Chapter 19: rules that must stay true.
pub mod even;
// Chapter 20: why a weak rule is not enough.
pub mod weak_rule;
