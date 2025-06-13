

pub fn arrange_phrase(phrase: &str) -> String {
    let split = phrase.split_whitespace().collect::<Vec<_>>();
    let mut res = vec![""; split.len()];
    println!("{:?}", split);
    println!("{:?}", res);
    
    for word in split {
        for ch in word.chars() {
            if ch.is_ascii_digit() {
                let index = ch.to_digit(10).unwrap() as usize - 1;
                res[index] = word;
                break;
            }
        }
    }
    
    res.join(" ")
}