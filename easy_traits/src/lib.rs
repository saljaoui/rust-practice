#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) -> Self;

    fn append_number(&mut self, nb_to_append: f64) -> Self;

    fn remove_punctuation_marks(&mut self) -> Self;
}

impl AppendStr for StringValue {
    fn append_str(&mut self, str_to_append: String) -> Self{
        self.value.push_str(&str_to_append);
        Self {
            value: self.value.clone()
        }
    }
    fn remove_punctuation_marks(&mut self) -> Self {
        let mut res: String = String::new();

        for s in self.value.chars() {
            // println!("{:?}", s);
            if !s.is_ascii_punctuation() || s == '-' {
                res.push(s)
            }
        }
        self.value = res;

        Self {
            value: self.value.clone()
        }
    }

    fn append_number(&mut self, nb_to_append: f64) -> Self {
        self.value.push_str(&nb_to_append.to_string());
        Self {
            value: self.value.clone()
        }
    }
}

 #[test]
    fn test_append_number() {
        let mut str_aux = StringValue {
            value: String::from(""),
        };

        assert_eq!(String::from("-1"), str_aux.append_number(-1.0).value);

        assert_eq!(String::from("-15"), str_aux.append_number(5.0).value);

        assert_eq!(String::from("-155.5"), str_aux.append_number(5.5).value);

        assert_eq!(
            String::from("-1555"),
            str_aux.remove_punctuation_marks().value
        );
    }
