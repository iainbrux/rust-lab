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
    let codes_vec: Vec<_> = names.iter().filter_map(|n| code_of(n)).collect();

    codes_vec
}

pub fn names_below(limit: u8) -> Vec<String> {
    let names_vec: Vec<_> = KEYS
        .iter()
        .filter(|(_,c)| limit > *c)
        .map(|(k,_)| k.to_string())
        .collect();

    names_vec
}

pub fn require(key: &str) -> Result<u8, String> {
    code_of(key).ok_or_else(|| format!("no key named '{key}'"))
}

pub fn parse_delay(delay: &str) -> Result<u32, String> {
    delay.parse::<u32>().map_err(|e| format!("not a delay: '{delay}' ({e})"))
}

pub fn longer_than(length: usize) -> impl Fn(&str) -> bool {
    move |k| k.len() > length
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_of() {
        assert_eq!(code_of("enter"), Some(0x28));
        assert_eq!(code_of("space"), Some(0x2C));
        assert_eq!(code_of("ESC"), None);
        assert_eq!(code_of(""), None);
        assert_eq!(code_of("esc"), Some(0x29))
    }

    #[test]
    fn test_label() {
        assert_eq!(label(0x29), String::from("esc"));
        assert_eq!(label(0x2C), String::from("space"));
        assert_eq!(label(0x50), String::from("0x50"));
        assert_eq!(label(0x05), String::from("0x05"));
        assert_eq!(label(0xE1), String::from("0xE1"))
    }

    #[test]
    fn test_codes_for() {
        assert_eq!(codes_for(&["esc", "nope", "tab"]), vec![0x29, 0x2B]);
        assert_eq!(codes_for(&["tab", "tab"]), vec![0x2B, 0x2B]);
        assert!(codes_for(&["nope", "ESC"]).is_empty());
        assert!(codes_for(&[]).is_empty())
    }

    #[test]
    fn test_names_below() {
        assert_eq!(names_below(0x2B), vec!["enter", "esc"]);
        assert_eq!(names_below(0x29), vec!["enter"]);
        assert!(names_below(0x28).is_empty());
        assert_eq!(names_below(0xFF), vec!["enter", "esc", "tab", "space"]);
    }

    #[test]
    fn test_require() {
        assert_eq!(require("esc"), Ok(0x29));
        assert_eq!(require("nope"), Err(String::from("no key named 'nope'")));
        assert_eq!(require(""), Err(String::from("no key named ''")))
    }

    #[test]
    fn test_parse_delay() {
        assert_eq!(parse_delay("300"), Ok(300));
        assert_eq!(parse_delay("0"), Ok(0));
        assert_eq!(parse_delay("abc"), Err(String::from("not a delay: 'abc' (invalid digit found in string)")));
        assert_eq!(parse_delay(""), Err(String::from("not a delay: '' (cannot parse integer from empty string)")));
        assert_eq!(parse_delay("-1"), Err(String::from("not a delay: '-1' (invalid digit found in string)")));
    }

    #[test]
    fn test_longer_than() {
        let f = longer_than(3);

        assert!(f("space"));
        assert!(f("enter"));
        assert!(!f("esc"));
        assert!(!longer_than(0)(""));
        assert!(longer_than(0)("a"));
    }

    #[test]
    fn experiments() {
        let names = ["esc", "tab"];

        names.iter().map(|n| { println!("looking at {n}"); n.len() });
    }
}
