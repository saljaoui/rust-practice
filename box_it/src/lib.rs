pub fn transform_and_save_on_heap(s: String) -> Box<Vec<u32>> {
    let mut res = Box::new(vec![]);
    let split: Vec<&str> = s.split_whitespace().collect();
    for s in &split {
        if s.contains("k") {
            let num = s.trim_matches('k').parse::<f32>().unwrap() * 1000.0;
            // println!("{:?}", (num.parse::<f32>().unwrap() * 1000.0) as u32);
            res.push(num as u32);


        } else {
            // println!("{:?}", s.parse::<u32>().unwrap());
            res.push(s.parse::<u32>().unwrap());
        }
    }
    // println!("{:?}", split);
    res
}


pub fn take_value_ownership(a: Box<Vec<u32>>) -> Vec<u32> {
    let res: Vec<u32> = *a;
    res
}