pub fn talking(text: &str) -> &str {
    if text == "" {
        return "Just say something!";
    }
    
    if is_all_uppercase(text) && text.contains("!") {
        return "There is no need to yell, calm down!";
    } else if  is_all_uppercase(text) && text.contains("?") {
        return "Quiet, I am thinking!";
    } else if text.contains("?") {
        return "Sure.";
    } else {
        return "Interesting";
    }
    ""
}

fn is_all_uppercase(text: &str) -> bool {
    // println!("{:?}", text);
    for t in text.chars() {
        if t.is_alphabetic() && t.is_lowercase() {
            // println!(">>>{:?}", t);
            return false;
        }
    }
    true
}