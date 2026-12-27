// Rules that must stay true: in a struct, and inside a loop.

// A counter with one rule: the number is always even. A rule that must always stay true is
// called an invariant.
pub struct Even {
    n: u64,
}

impl Even {
    // 0 is even, so the rule is true from the start.
    pub fn new() -> Self {
        Self { n: 0 }
    }

    pub fn value(&self) -> u64 {
        self.n
    }

    // Rattle would prove this rule. In normal Rust we check it after each change.
    fn check(&self) {
        assert!(self.n % 2 == 0, "the number must stay even, but it is {}", self.n);
    }

    // Even + 2 is still even.
    pub fn step(&mut self) {
        self.n += 2;
        self.check();
    }
}

// Adds 1 + 2 + ... + n, and checks two rules in every round.
pub fn sum_to(n: u64) -> u64 {
    let mut i = 0;
    let mut sum = 0;
    while i < n {
        // How many rounds are left. Used below to show that the loop must end.
        let left = n - i;
        i += 1;
        sum += i;
        // Loop invariant: the sum so far always matches the formula.
        assert_eq!(sum, i * (i + 1) / 2);
        // Measure: the work left gets smaller every round, so the loop ends.
        assert!(n - i < left);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_even() {
        let mut e = Even::new();
        for _ in 0..5 {
            e.step();
        }
        assert_eq!(e.value(), 10);
    }

    #[test]
    fn sum_is_right() {
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(4), 10);
        assert_eq!(sum_to(100), 5050);
    }
}
