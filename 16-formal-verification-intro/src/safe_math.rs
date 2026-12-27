// Subtraction that never fails by surprise.
//
// The test tries every possible input. A proof gives the same certainty, also when there are
// too many inputs to try.

// u8 holds only 0 to 255. checked_sub gives None when the answer would be below 0.
pub fn safe_diff(a: u8, b: u8) -> Option<u8> {
    a.checked_sub(b)
}

// This part is built only for "cargo test".
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_diff() {
        // Two loops try every possible pair: 256 x 256 = 65,536.
        for a in 0..=u8::MAX {
            for b in 0..=u8::MAX {
                match safe_diff(a, b) {
                    // We got a number: adding b back must give a. u16 has room for the bigger
                    // sum.
                    Some(res) => {
                        assert_eq!((res as u16) + (b as u16), a as u16);
                    }
                    // We got nothing: that is only right when a is smaller than b.
                    None => {
                        assert!(a < b);
                    }
                }
            }
        }
    }
}
