pub fn capitalize_first(input: &str) -> String {
    let mut res = String::new();
    for (i, n) in input.chars().enumerate() {
        if i == 0 {
        res.push_str(&n.to_uppercase().to_string())
        } else {
            res.push_str(&n.to_string())
        }
    }
    res
}

pub fn title_case(input: &str) -> String {
    // let split = input.split_whitespace();
    let mut res = String::new();
    let mut next: bool = true; 
    for s in input.chars() {
        if next && s.is_lowercase() {
            res.push_str(&s.to_uppercase().to_string());
            next = false
        } else {
            res.push_str(&s.to_string());
        }
        if s.is_whitespace() {
            next = true
        }

    }
    res.to_string()
}

pub fn change_case(input: &str) -> String {
    let mut res = String::new();
    for n in input.chars() {
        if n.is_uppercase() {
        res.push_str(&n.to_lowercase().to_string())
        } else if n.is_lowercase() {
            res.push_str(&n.to_uppercase().to_string())
        } else {
            res.push_str(&n.to_string())
        }
    }
    res
}