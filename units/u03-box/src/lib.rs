#[derive(Debug, PartialEq)]
pub enum Fault {
    Timeout,
    Busy,
    Step { index: usize, source: Box<Fault> },
}

impl Fault {
    pub fn wrap(self, index: usize) -> Fault {
        Fault::Step {
            index,
            source: Box::new(self),
        }
    }

    pub fn depth(&self) -> usize {
        match self {
            Fault::Step { source, .. } => source.depth() + 1,
            _ => 0,
        }
    }

    pub fn into_root(self) -> Fault {
        match self {
            Fault::Step { source, .. } => source.into_root(),
            fault => fault,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_fault() {
        let fault = Fault::Busy;

        assert_eq!(fault.depth(), 0);
        assert_eq!(fault.into_root(), Fault::Busy)
    }

    #[test]
    fn wrapped_twice() {
        let fault = Fault::Timeout.wrap(6).wrap(7);

        assert_eq!(fault.depth(), 2);
        assert_eq!(fault.into_root(), Fault::Timeout)
    }

    #[test]
    fn box_size() {
        assert_eq!(size_of::<Box<Fault>>(), size_of::<usize>())
    }

    #[test]
    fn big_box() {
        assert_eq!(size_of::<Box<[u8; 4096]>>(), size_of::<usize>());
        assert_eq!(size_of::<[u8; 4096]>(), 4096)
    }

    #[test]
    fn experiment() {
        let f = Fault::Busy;
        let w = f.wrap(3);
        
        assert_eq!(f.wrap(4), 4);
        assert_eq!(w.depth(), 3)
    }
}
