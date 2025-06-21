pub fn talking(text: &str) -> &str {
    if text.trim() == "" {
        return "Just say something!";
    }
    if is_all_uppercase(text) && text.contains("?") {
        return "Quiet, I am thinking!";
    } else if !is_all_uppercase(text) && text.contains("!") {
        return "Interesting";
    } else if text[text.len()-1..text.len()].contains("?") {
        return "Sure.";
    } else if is_all_uppercase(text) || text.contains("!") {
        return "There is no need to yell, calm down!";
    } else {
        return "Interesting";
    }
}

fn is_all_uppercase(text: &str) -> bool {
    let mut has_alpha = false;
    for t in text.chars() {
        if t.is_alphabetic() {
            has_alpha = true;
            if t.is_lowercase() {
                return false;
            }
        }
    }
    has_alpha
}
