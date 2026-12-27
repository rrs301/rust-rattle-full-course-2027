// A contract says what a function promises. Rattle can prove it. In normal Rust we write it as
// a comment and test it.

// The result is the larger of x and y.
pub fn max(x: u8, y: u8) -> u8 {
    if x < y {
        y
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    // A normal test: one example.
    fn one_example() {
        assert_eq!(max(9, 4), 9);
    }

    #[test]
    // All 65,536 pairs. For u8 this is possible. For bigger types it is not, and that is where
    // a proof helps.
    fn every_pair() {
        for x in 0..=u8::MAX {
            for y in 0..=u8::MAX {
                let res = max(x, y);
                // The full promise: not smaller than x or y, and equal to one of them.
                assert!(
                    res >= x && res >= y && (res == x || res == y),
                    "Failed for x = {x} and y = {y}"
                );
            }
        }
    }
}
