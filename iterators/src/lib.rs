#[derive(Copy, Clone, Debug)]
pub struct Collatz {
    pub v: u64,
}

impl Iterator for Collatz {
    type Item = Self;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.v;

        if current == 1 {
            return None;
        } else if current % 2 == 0 {
            self.v = current / 2;
        } else {
            self.v = current * 3 + 1;
        }

        Some(Collatz { v: current })
    }
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Self { v: n }
    }
}

pub fn collatz(n: u64) -> usize {
     if n == 1 || n == 0 {
        return 0;
    } else if n % 2 == 0 {
        return 1 + collatz(n / 2);
    } else {
        return 1 + collatz(3 * n + 1);
    }
}
