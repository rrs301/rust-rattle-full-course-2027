// Chapter 7: Structs, methods and associated functions
//
// A small user account with a balance.
//
// Run it: cargo run (project 5 shows a safer way to store money: whole numbers)
//
// Practice: Add a new method fn withdraw(&mut self, amount: f64) -> bool to the UserAccount
// impl block. Check if self.balance is greater than or equal to amount; if so, subtract amount
// and return true, otherwise print an insufficient funds message and return false. Call it
// from main.

// A struct groups values that belong together.
struct UserAccount {
    username: String,
    email: String,
    balance: f64,
    is_active: bool,
}

// The functions that belong to UserAccount.
impl UserAccount {
    // Has no self, so it is called as UserAccount::new(...). It builds a new account.
    fn new(username: &str, email: &str) -> Self {
        UserAccount {
            username: username.to_string(),
            email: email.to_string(),
            balance: 0.0,
            is_active: true,
        }
    }

    // &self: this method only reads the account.
    fn display(&self) {
        println!(
            "User: {}, Email: {}, Balance: ${:.2}, Active: {}",
            self.username, self.email, self.balance, self.is_active
        );
    }

    // &mut self: this method changes the account.
    fn deposit(&mut self, amount: f64) {
        self.balance += amount;
        println!("Deposited: ${:.2}", amount);
    }
}

fn main() {
    // "mut" is needed because deposit changes the account.
    let mut account = UserAccount::new("alice", "alice@example.com");
    account.display();
    account.deposit(50.0);
    account.display();
}
