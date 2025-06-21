pub fn is_pangram(s: &str) -> bool {
    let mut res: String = String::new();
    for i in s.chars() {
        for new in i.to_lowercase() {
            if !res.contains(&new.to_string()) && new >=  'a' && new <= 'z' {
                res.push(new);
            }
        }
    }
    println!("{:?}", res);
    res.len() == 26
}