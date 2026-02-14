pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    #[ignore]
    fn it_works1() {
        let result = add(2, 3);
        assert_eq!(result, 5);
    }

    #[test]
    fn it_works2() {
        let result = add(2, 3);
        assert!(result == 4, "Expected 2 + 2 to be 4, but got {}", result);
    }

    #[should_panic]
    #[test]
    fn test_add_failure() {
        let result: Result<i32, String> = Err(String::from("Forced error for testing"));
        assert!(result.is_err());
    }
}
