use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    let mut sum = 0;
    for number in list {
        sum += number;
    }
    sum as f64 / list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
let mut vec: Vec<i32> = list.iter().cloned().collect();
vec.sort();
if list.len() % 2 != 0 {
    return vec[list.len()/2];
}
(vec[list.len()/2 - 1] + vec[list.len()/2]) / 2
}

pub fn mode(list: &[i32]) -> i32 {
    let mut hashmap = HashMap::new();
    let mut vec_numbers= vec![];
    for l in list {
        let count = hashmap.entry(l).or_insert(0);
        if !vec_numbers.contains(l) {
        *count += 1;
        } else {
        *count += 1;
        }
        vec_numbers.push(*l)
    }

    let mut max: i32 = 0;
    let mut res: i32 = 0;
    for (i, n) in &hashmap {
        if max < *n {
            max = *n;
            res = **i
        }

    }
    println!("{:?}", hashmap);
    println!("{:?}", vec_numbers);
    res
}