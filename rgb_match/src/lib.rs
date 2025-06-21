#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
        println!("{:?}", first);
        println!("{:?}", second);
        
        if self.a == first {
            match second {
                val if val == self.a => self.a = first,
                val if val == self.b => self.b = first,
                val if val == self.g => self.g = first,
                _ => self.r = first,
            }
            self.a = second;
        } else if self.b == first {
            match second {
                val if val == self.a => self.a = first,
                val if val == self.b => self.b = first,
                val if val == self.g => self.g = first,
                _ => self.r = first,
            }
            self.b = second;
        } else if self.g == first {
            match second {
                val if val == self.a => self.a = first,
                val if val == self.b => self.b = first,
                val if val == self.g => self.g = first,
                _ => self.r = first,
            }
            self.g = second;
        } else {
            match second {
                val if val == self.a => self.a = first,
                val if val == self.b => self.b = first,
                val if val == self.g => self.g = first,
                _ => self.r = first,
            }
            self.r = second;
        }
        
        self
    }
}