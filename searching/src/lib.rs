pub fn search(array: &[i32], key: i32) -> Option<usize> {
    let mut res: usize = 0;
    for a in array {
        if *a == key {
            return Some(res);
        } else {
            res += 1;
        }
    }
    Some(0)
}