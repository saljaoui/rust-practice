pub fn arrange_phrase(phrase: &str) -> String {
    let split = phrase.split_whitespace().collect::<Vec<_>>();
    let mut res = vec![String::new(); split.len()];
    println!("{:?}", split);
    println!("{:?}", res);
    
    for word in split {
        let mut correctWord = String::new();
        for ch in word.chars() {
            if ch.is_ascii_digit() {
                let index = ch.to_digit(10).unwrap() as usize - 1;
                for w in word.chars() {
                    if !w.is_numeric() {
                        correctWord.push_str(&w.to_string());
                    }
                }
                res[index] = correctWord;
                break;
            }
        }
    }
    res.join(" ")
}