#[derive(Debug, PartialEq)]
pub enum BindError {
    UnknownKey,
    ZeroDelay,
    TooSlow(u32, u32),
}

#[derive(Debug, PartialEq)]
pub struct Binding {
    code: u8,
    delay: u8,
}

impl Binding {
    pub fn new(key: &str, delay_ms: u32) -> Result<Binding, BindError> {
        let code = match code_for(key) {
            Some(k) => k,
            None => return Err(BindError::UnknownKey),
        };

        if delay_ms == 0 {
            Err(BindError::ZeroDelay)
        } else if delay_ms > 50 {
            Err(BindError::TooSlow(delay_ms, 50))
        } else {
            Ok(Binding {
                code,
                delay: delay_ms as u8,
            })
        }
    }
}

pub fn report(name: &str, delay: u32) -> String {
    match Binding::new(name, delay) {
        Ok(Binding { delay, .. }) => format!("bound with a {delay}ms delay").to_string(),
        Err(BindError::UnknownKey) => String::from("no such key"),
        Err(BindError::ZeroDelay) => String::from("the delay must be at least 1ms"),
        Err(BindError::TooSlow(provided, delay)) => {
            format!("{provided}ms is over the {delay}ms limit").to_string()
        }
    }
}

pub fn code_for(key: &str) -> Option<u8> {
    match key {
        "enter" => Some(0x28),
        "esc" => Some(0x29),
        "tab" => Some(0x2B),
        "space" => Some(0x2C),
        _ => None,
    }
}

pub fn known_codes(names: &[&str]) -> Vec<u8> {
    let mut known: Vec<u8> = vec![];

    for key in names {
        if let Some(key) = code_for(key) {
            known.push(key)
        }
    }

    known
}

// pub fn code_or(name: &str, fallback: u8) -> u8 {
//     match code_for(name) {
//         Some(key) => key,
//         None => fallback
//     }
// }

// The below line performs the same code as above, and is shorter
pub fn code_or(name: &str, fallback: u8) -> u8 {
    code_for(name).unwrap_or(fallback)
}

#[derive(Debug, PartialEq)]
pub enum LookupError {
    NotFound
}

pub fn code_for_result() -> Result<u8, LookupError> {
    
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_names() {
        assert_eq!(code_for("esc"), Some(0x29));
        assert_eq!(code_for("space"), Some(0x2C))
    }

    #[test]
    fn test_unknown_names() {
        assert_eq!(code_for("ESC"), None);
        assert_eq!(code_for(""), None)
    }

    #[test]
    fn test_known_codes() {
        assert_eq!(known_codes(&["esc", "nope", "tab"]), vec![0x29, 0x2B]);
        assert_eq!(known_codes(&[]), vec![])
    }

    #[test]
    fn test_fallback() {
        assert_eq!(code_or("tab", 0), 0x2B);
        assert_eq!(code_or("nope", 0), 0)
    }

    #[test]
    fn test_binding_ok() {
        assert_eq!(
            Binding::new("enter", 50),
            Ok(Binding {
                code: 0x28,
                delay: 50
            })
        );
    }


    #[test]
    fn test_binding_err() {
        assert_eq!(Binding::new("nope", 10), Err(BindError::UnknownKey));
        assert_eq!(Binding::new("esc", 0), Err(BindError::ZeroDelay));
        assert_eq!(Binding::new("esc", 51), Err(BindError::TooSlow(51, 50)));
        assert_eq!(Binding::new("esc", 300), Err(BindError::TooSlow(300, 50)));
        assert_eq!(Binding::new("nope", 0), Err(BindError::UnknownKey));
    }

    #[test]
    fn test_report() {
        assert_eq!(report("esc", 10), "bound with a 10ms delay");
        assert_eq!(report("nope", 10), "no such key");
        assert_eq!(report("esc", 0), "the delay must be at least 1ms");
        assert_eq!(report("esc", 300), "300ms is over the 50ms limit");
        assert_eq!(report("nope", 0), "no such key");
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn test_unwrap_on_none() {
        code_for("nope").unwrap();
    }

    #[test]
    #[should_panic(expected = "binding esc at 300ms: TooSlow(300, 50)")]
    fn test_expect_on_err() {
        Binding::new("esc", 300).expect("binding esc at 300ms");
    }
}
