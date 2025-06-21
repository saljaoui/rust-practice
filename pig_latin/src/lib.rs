pub fn pig_latin(text: &str) -> String {
    let vowels = "aeiou";
    let first: &str = &text[0..1];
    
    if vowels.contains(first) {
        return (text.to_string() + "ay").to_string();
    }
    
    let mut consonant: String = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    
    if i < chars.len() - 1 && chars[i + 1] == 'q' && i + 2 < chars.len() && chars[i + 2] == 'u' {
        consonant.push(chars[i]);
        consonant.push('q');

        consonant.push('u');

        i += 3
    } else {
        for t in text.chars() {
            if vowels.contains(&t.to_string()) {
                break;

            } else {
                consonant.push(t);
            }
        }

    }
    
    let mut res: String = (&text[consonant.len()..text.len()]).to_string();
    res.push_str(&consonant);
    res.push_str("ay");
    res
}