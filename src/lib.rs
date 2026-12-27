/// Returns true if `n` is prime.
/// Returns false if `n` is not prime.
pub fn check_prime(num: u64) -> bool {
    if num < 2 {
        return false;
    }
    if num.is_multiple_of(2) {
        return num == 2;
    }
    let mut i = 3;
    while i <= num / i {
        if num.is_multiple_of(i) {
            return false;
        }
        i += 2;
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::check_prime;

    #[test]
    fn test_9() {
        assert!(!(check_prime(9)));
    }

    #[test]
    fn test_3() {
        assert!(check_prime(3));
    }

    #[test]
    fn test_9293() {
        assert!(check_prime(9293));
    }

    #[test]
    fn test_18446744073709551615() {
        assert!(!(check_prime(18446744073709551615)));
    }

    #[test]
    fn test_largest_u64_prime() {
        assert!(check_prime(18446744073709551557));
    }
}
