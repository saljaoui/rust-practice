pub fn rotate(input: &str, key: i8) -> String {
    let mut res: String = String::new();
    for i in input.chars() {
        if i.is_uppercase() {
            let mut new_i = i as i32 + key as i32;
            // println!("{:?}", new_i);
            let mut new_i = new_i as u8;
            // println!("{:?}", new_i);
            if new_i > b'Z' {
                new_i = (new_i - b'Z') + b'A' - 1;
                res.push(new_i as char)
            } else if new_i < b'A' {
                new_i = b'Z' - (b'A' - new_i) + 1;
                res.push(new_i as char)
            } else {
                res.push(new_i as char)
            }
        } else if i.is_lowercase() {
            let mut new_i = i as i32 + key as i32;
            let mut new_i = new_i as u8;
            if new_i > b'z' {
                new_i = (new_i - b'z') + b'a' - 1;
                res.push(new_i as char)
            } else if new_i < b'a' {
                new_i = b'z' - (b'a' - new_i) + 1;
                res.push(new_i as char)
            } else {
                res.push(new_i as char)
            }
        } else {
            res.push(i)
        }
    }
    res
}