use std::collections::HashMap;

pub fn word_frequency_counter(words: &[&str]) -> HashMap<String, usize> {
    let mut hashMap_words = HashMap::new();
    let mut words_inserted: Vec<&str> = vec![];
    

    for word in words {
        let word_lower = word.to_lowercase();
        let count = hashMap_words.entry(word_lower).or_insert(0);

        if words_inserted.contains(word) {
        *count += 1
        } else {
        *count += 1
        }

        words_inserted.push(*word);
    }
        // println!("{:?}", words_inserted);

    hashMap_words
}

// pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {

// }