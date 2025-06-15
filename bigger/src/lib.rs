use std::collections::HashMap;

pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let mut max = 0;
    for i in h {
        if max < i.1 {
            max = i.1
        }
    }
    max
}