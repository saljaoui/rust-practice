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
        if self.numbers.len() < 1 {
            return None;
        }
        Some(self.numbers[self.numbers.len()-1..][0])
    }

    pub fn highest(&self) -> Option<u32> {
        if self.numbers.len() == 0 {
            return None;
        }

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
        if vec.len() >= 3 {
           return vec[vec.len()-3..].to_vec().into_iter().rev().collect();
        }
        vec.to_vec().into_iter().rev().collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list() {
        let expected = [30, 50, 20, 70];
        let n = Numbers::new(&expected);
        assert_eq!(n.list(), &expected);
    }

    #[test]
    fn test_latest() {
        let n = Numbers::new(&[100, 0, 90, 30]);
        let f = Numbers::new(&[]);
        assert_eq!(n.latest(), Some(30));
        assert!(
            f.latest().is_none(),
            "It should have been None, {:?}",
            f.latest()
        );
    }

    #[test]
    fn test_highest() {
        let n = Numbers::new(&[40, 100, 70]);
        let f = Numbers::new(&[]);
        assert_eq!(n.highest(), Some(100));
        assert!(
            f.highest().is_none(),
            "It should have been None, {:?}",
            f.highest()
        );
    }

    #[test]
    fn test_highest_three() {
        let e = Numbers::new(&[10, 30, 90, 30, 100, 20, 10, 0, 30, 40, 40, 70, 70]);
        let f = Numbers::new(&[40, 20, 40, 30]);
        let g = Numbers::new(&[30, 70]);
        let h = Numbers::new(&[40]);
        let i = Numbers::new(&[]);
        let j = Numbers::new(&[20, 10, 30]);
        assert_eq!(e.highest_three(), vec![100, 90, 70]);
        assert_eq!(f.highest_three(), vec![40, 40, 30]);
        assert_eq!(g.highest_three(), vec![70, 30]);
        assert_eq!(h.highest_three(), vec![40]);
        assert!(i.highest_three().is_empty());
        assert_eq!(j.highest_three(), vec![30, 20, 10]);
    }
}