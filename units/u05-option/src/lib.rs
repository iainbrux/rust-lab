#[derive(Debug, PartialEq)]
pub enum BindError {
    UnknownKey,
    ZeroDelay,
    TooSlow(u32, u32)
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
            None => return Err(BindError::UnknownKey)
        };

        if delay_ms == 0 {
            Err(BindError::ZeroDelay)
        } else if delay_ms > 50 {
            Err(BindError::TooSlow(delay_ms, 50))
        } else {
            Ok(Binding{
                code,
                delay: delay_ms as u8,
            })
        }
    }
}

pub fn report(name: &str, delay: u32){}

pub fn code_for(key: &str) -> Option<u8> {
    match key {
        "enter" => Some(0x28),
        "esc" => Some(0x29),
        "tab" => Some(0x2B),
        "space" => Some(0x2C),
        _ => None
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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(code_for("esc"), Some(0x29));
        assert_eq!(known_codes(&["esc", "nope"]), vec![0x29]);
        assert_eq!(code_or("nope", 0), 0)
    }
}
