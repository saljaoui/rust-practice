pub fn first_fifty_even_square() -> Vec<i32> {

    let mut res = vec![];
    for i in 2..=100 {
        if i % 2 == 0 {
            res.push((i as i32).pow(2))
        }
    } 
    res
}