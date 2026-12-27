// A digital wallet that can never pay out more than it holds.

// balance is private, so other code can change it only through deposit and withdraw. u64 is a
// whole number that is never negative.
pub struct Wallet {
    balance: u64,
}

impl Wallet {
    pub fn new(balance: u64) -> Self {
        Self { balance }
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    // In Rattle, "requires" and "ensures" would state these rules, and a proof would cover
    // every input. Here we check them while the program runs.
    pub fn deposit(&mut self, amount: u64) -> Result<(), String> {
        if amount == 0 {
            return Err("Deposit amount must be greater than zero".to_string());
        }
        // checked_add gives None if the number would become too big.
        match self.balance.checked_add(amount) {
            Some(new_balance) => {
                self.balance = new_balance;
                Ok(())
            }
            None => Err("Balance overflow".to_string()),
        }
    }

    // Requires: the amount is more than zero and not more than the balance. Ensures: new
    // balance = old balance - amount.
    pub fn withdraw(&mut self, amount: u64) -> Result<(), String> {
        if amount == 0 {
            return Err("Withdrawal amount must be greater than zero".to_string());
        }
        // checked_sub gives None when there is not enough money. Then the balance does not
        // change.
        match self.balance.checked_sub(amount) {
            Some(new_balance) => {
                self.balance = new_balance;
                Ok(())
            }
            None => Err("Not enough money".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // An empty wallet must never pay out.
    fn test_overdraft_refused() {
        let mut wallet = Wallet::new(0);
        let result = wallet.withdraw(5);
        assert!(result.is_err());
    }

    #[test]
    // Tries 10,100 combinations. After each one, the balance must be exactly right.
    fn test_withdraw_state_transitions() {
        for initial in 0..=100 {
            for amount in 1..=100 {
                let mut wallet = Wallet::new(initial);
                if initial >= amount {
                    assert!(wallet.withdraw(amount).is_ok());
                    assert_eq!(wallet.balance(), initial - amount);
                } else {
                    assert!(wallet.withdraw(amount).is_err());
                    assert_eq!(wallet.balance(), initial);
                }
            }
        }
    }
}
