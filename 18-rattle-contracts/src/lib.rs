// Chapter 18: Rattle deep dive 1 - contracts
//
// This is a library, so there is no main.rs. We run it with tests in normal Rust. You do not
// need to install Rattle.
//
// Run it: cargo test --lib contracts
//
// Practice: In src/contracts.rs, write a min function for two u8 values with its promise as a
// comment. Then write a test that tries every pair.

// Chapter 16: subtraction that cannot go below zero.
pub mod safe_math;
// Chapter 17: the digital wallet.
pub mod wallet;
// Chapter 18: a function with a written promise.
pub mod contracts;
