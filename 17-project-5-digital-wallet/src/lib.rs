// Chapter 17: PROJECT 5 - Safe digital wallet
//
// This is a library, so there is no main.rs. We run it with tests in normal Rust. You do not
// need to install Rattle.
//
// Run it: cargo test --lib and then: cargo run --example wallet
//
// Practice: Add a transfer function fn transfer(from: &mut Wallet, to: &mut Wallet, amount:
// u64) -> Result<(), String> that moves funds between two wallets, ensuring that if either the
// withdrawal or deposit fails, neither wallet balance changes.

// Chapter 16: subtraction that cannot go below zero.
pub mod safe_math;
// Chapter 17: the digital wallet.
pub mod wallet;
