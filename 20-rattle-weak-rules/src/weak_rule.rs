// A proof only shows that the code follows the rule you wrote. If the rule is too weak, wrong
// code can pass.

// Correct version. Try to replace the body with Some(balance): one test still passes, and the
// other finds the mistake.
pub fn withdraw(balance: u64, amount: u64) -> Option<u64> {
    balance.checked_sub(amount)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    // The weak rule: true, but it says too little. A withdraw that takes nothing also passes.
    fn never_goes_up() {
        for balance in 0..=100 {
            for amount in 0..=100 {
                if let Some(new_balance) = withdraw(balance, amount) {
                    assert!(new_balance <= balance);
                }
            }
        }
    }

    #[test]
    // The full rule: exactly the right amount is taken, or the withdrawal is refused.
    fn takes_the_exact_amount() {
        for balance in 0..=100 {
            for amount in 0..=100 {
                let expected = if amount <= balance {
                    Some(balance - amount)
                } else {
                    None
                };
                assert_eq!(withdraw(balance, amount), expected);
            }
        }
    }
}
