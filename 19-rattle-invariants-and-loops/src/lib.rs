// Chapter 19: Rattle deep dive 2 - invariants and loops
//
// This is a library, so there is no main.rs. We run it with tests in normal Rust. You do not
// need to install Rattle.
//
// Run it: cargo test --lib even
//
// Practice: Add a function step_back to Even that takes away 2, but only when the number is at
// least 2. Check the rule after the change, and test it.

// Chapter 16: subtraction that cannot go below zero.
pub mod safe_math;
// Chapter 17: the digital wallet.
pub mod wallet;
// Chapter 18: a function with a written promise.
pub mod contracts;
// Chapter 19: rules that must stay true.
pub mod even;
