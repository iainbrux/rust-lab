#[derive(Debug, PartialEq)]
pub struct Inbox {
    queue: Vec<u16>,
}

impl Inbox {
    pub fn new() -> Inbox {
        Inbox { queue: Vec::new() }
    }

    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    pub fn push(&mut self, val: u16) {
        self.queue.push(val)
    }

    pub fn take_all(&mut self) -> Vec<u16> {
        std::mem::take(&mut self.queue)
    }
}

impl Default for Inbox {
    fn default() -> Self {
        Inbox::new()
    }
}

pub fn total(slice: &[u16]) -> u32 {
    let mut sum: u32 = 0;

    for num in slice {
        sum += u32::from(*num);
    }

    sum
}

pub fn clamp_all(slice: &mut [u16], max: u16) {
    for num in slice {
        if *num > max {
            *num = max;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inbox_round_trip() {
        let mut inbox = Inbox::new();
        assert_eq!(inbox.queued(), 0);

        inbox.push(5);
        inbox.push(9);
        assert_eq!(inbox.queued(), 2);

        let t = inbox.take_all();
        assert_eq!(t, [5u16, 9]);
        assert_eq!(inbox.queued(), 0);

        assert_eq!(inbox.take_all(), Vec::new())
    }

    #[test]
    fn total_ordinary() {
        let ordinary = [1u16, 2, 3];
        assert_eq!(total(&ordinary), 6)
    }

    #[test]
    fn total_no_overflow() {
        let may_overflow = [u16::MAX, u16::MAX];
        assert_eq!(total(&may_overflow), 131070);
    }

    #[test]
    fn clamp() {
        let mut list = [5u16, 120, 30, 200, 100];
        clamp_all(&mut list, 100);
        assert_eq!(list, [5u16, 100, 30, 100, 100])
    }

    #[test]
    fn two_readers() {
        let mut inbox = Inbox::new();
        inbox.push(23);
        inbox.push(17);
        inbox.push(31);

        let r1 = &inbox;
        let r2 = &inbox;

        assert_eq!(r1.queued(), 3);
        assert_eq!(r2.queued(), 3);
    }
}
