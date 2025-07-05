#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}

impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Self {
            numbers: numbers
        }
    }

    pub fn list(&self) -> &[u32] {
        self.numbers
    }

    pub fn latest(&self) -> Option<u32> {
        Some(self.numbers[self.numbers.len()-1..][0])
    }

    pub fn highest(&self) -> Option<u32> {
        let mut res: u32 = 0;
        for i in self.numbers {
            if *i > res {
                res = *i
            }
        }
        Some(res)
    }

    pub fn highest_three(&self) -> Vec<u32> {
        let mut vec = self.numbers.clone().to_vec();
        vec.sort();
        vec[vec.len()-3..].to_vec().into_iter().rev().collect()
    }
}