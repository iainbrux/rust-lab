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
    #[should_panic(expected = "attempt to add with overflow")]
    fn it_should_panic_on_overflow() {
        let _result = add(u64::MAX, 1);
    }
}
