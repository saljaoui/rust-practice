pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let mut vec: Vec<usize> = vec![];
    if arr.len() == 1 {
        return vec;
    }
    for i in &arr {
        vec.push(res(&arr, *i))
    }
    vec
}
fn res(arr: &Vec<usize>, i: usize ) -> usize {
    let mut res: usize = 1;
    for a in arr {
        if *a != i {
            res *= a
        }
    }
    res
}