// Uses the wallet from src/wallet.rs. Run it: cargo run --example wallet

use rust_bootcamp::wallet::Wallet;

fn main() {
    // Start with 100, add 50, take 30: the balance is 120.
    let mut wallet = Wallet::new(100);
    wallet.deposit(50).expect("Deposit failed");
    wallet.withdraw(30).expect("Withdraw failed");
    println!("Balance: {}", wallet.balance());

    // 500 is more than the wallet holds, so it is refused and the balance stays 120.
    match wallet.withdraw(500) {
        Ok(_) => println!("Withdrawal succeeded"),
        Err(err) => println!("Withdrawal refused: {err}, balance is still: {}", wallet.balance()),
    }
}
