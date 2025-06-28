#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String);

    // fn append_number(&mut self, nb_to_append: f64) -> Self;

    fn remove_punctuation_marks(&mut self);
}

impl AppendStr for StringValue {
    fn append_str(&mut self, str_to_append: String) {
        self.value.push_str(&str_to_append);
    }
    fn remove_punctuation_marks(&mut self) {
        let mut res: String = String::new();

        for s in self.value.chars() {
            // println!("{:?}", s);
            if !s.is_ascii_punctuation() {
                res.push(s)
            }
        }
        self.value = res
    }
}
