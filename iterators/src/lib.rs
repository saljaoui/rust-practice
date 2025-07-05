#[derive(Copy, Clone)]
pub struct Collatz {
    pub v: u64,
}

// impl Iterator for Collatz {
//     type Item = u64;
//     fn next(&mut self) -> Option<Self::Item> {
//         let current = self.curr;

//         self.curr = self.next;
//         self.next = current + self.next;
//         Some(current)
//     }
// }

// impl Collatz {
// 	pub fn new(n: u64) -> Self {}
// }

pub fn collatz(n: u64) -> usize {
     if n == 1 || n == 0 {
        return 0;
    } else if n % 2 == 0 {
        return 1 + collatz(n / 2);
    } else {
        return 1 + collatz(3 * n + 1);
    }
}
