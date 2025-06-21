pub fn is_pangram(s: &str) -> bool {
    let mut res: String = String::new();
    for i in s.chars() {

        if !res.contains(&i.to_string()) && (i.is_lowercase() || i.is_uppercase()) {
            res.push(i);
        }
    }
    res.len() == 26
}