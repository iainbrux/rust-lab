// We must specify both Copy and Clone as Clone is a supertrait of Copy
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Ticks(u16);

impl Ticks {
    pub fn halved(self) -> Ticks {
        Ticks(self.0 / 2)
    }
}

// The trait Copy cannot be implemented for this type [E0204]
// #[derive(Debug, Clone, PartialEq, Copy)]
#[derive(Debug, Clone, PartialEq)]
// Trait Copy is not implemented for String
pub struct Label(String);

impl Label {
    pub fn shout(self) -> Label {
        Label(self.0.to_uppercase())
    }

    pub fn into_text(self) -> String {
        self.0
    }
}

pub fn char_count(label: Label) -> usize {
    label.0.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_is_usable_after_halved() {
        let ticks = Ticks(10);
        ticks.halved();

        // this still compiles because the type passed into Ticks is a u16 and the struct is able
        // to implement the copy trait due to the type used.
        assert_eq!(ticks, Ticks(10));
    }

    #[test]
    fn it_reads_through_a_reference() {
        let t1 = Ticks(10);
        let t2 = &t1;
        let t3 = *t2;

        assert_eq!(t1, t3);

        t1.halved();

        assert_eq!(t3.0, 10)
    }

    #[test]
    fn char_count_returns_correct_label_char_count() {
        let label = Label(String::from("counter strike 2"));
        assert_eq!(char_count(label), 16);
    }

    #[test]
    fn cloned_label_works_after_passing_original_to_char_count() {
        let l1 = Label(String::from("csgo"));
        let l2 = l1.clone();

        assert_eq!(char_count(l1), 4);
        assert_eq!(l2, Label(String::from("csgo")));
    }

    #[test]
    fn shout_followed_by_into_text_gives_uppercase() {
        let label = Label(String::from("tomomi miyagawa"));

        assert_eq!(label.shout().into_text(), String::from("TOMOMI MIYAGAWA"));
    }
}
