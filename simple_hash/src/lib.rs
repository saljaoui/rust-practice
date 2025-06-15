use std::collections::HashMap;

pub fn word_frequency_counter<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    let mut hashMap_words = HashMap::new();
    let mut words_inserted: Vec<&str> = vec![];
    

    for word in words {
        let count = hashMap_words.entry(*word).or_insert(0);

        if words_inserted.contains(word) {
        *count += 1
        } else {
        *count += 1
        }

        words_inserted.push(*word);
    }

    hashMap_words
}

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
    frequency_count.len()
}