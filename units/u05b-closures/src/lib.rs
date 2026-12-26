pub const KEYS: &[(&str, u8)] = &[("enter", 0x28), ("esc", 0x29), ("tab", 0x2B), ("space", 0x2C)];

pub fn code_of(key: &str) -> Option<u8> {
    KEYS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, c)| *c)
}

pub fn label(code: u8) -> String {
    KEYS
        .iter()
        .find(|(_, c)| *c == code)
        .map(|(k, _)| k.to_string())
        .unwrap_or_else(|| format!("0x{code:02X}"))
}

pub fn codes_for(names: &[&str]) -> Vec<u8> {

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_of() {
        assert_eq!(code_of("enter"), Some(0x28));
        assert_eq!(code_of("space"), Some(0x2C));
        assert_eq!(code_of("ESC"), None);
        assert_eq!(code_of(""), None)
    }

    #[test]
    fn test_label() {
        assert_eq!(label(0x29), String::from("esc"));
        assert_eq!(label(0x2C), String::from("space"));
        assert_eq!(label(0x50), String::from("0x50"));
        assert_eq!(label(0x05), String::from("0x05"));
        assert_eq!(label(0xE1), String::from("0xE1"))
    }
}
