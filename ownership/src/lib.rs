pub fn first_subword(mut s: String) -> String {
    let mut res: String = String::new();
    for (i, n) in s.chars().enumerate() {
        // println!("{:?}", i);
        if (n.is_uppercase() || n == '_' ) && i != 0 {
            break
        }
        res.push_str(&n.to_string());
    }
    res
}
