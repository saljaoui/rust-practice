use nikisas::*;

pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    (c, (c as f64).exp(), (c as f64).ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut res = String::new();
    for i in a.split_whitespace().collect::<Vec<_>>() {
        res.push_str(&(i.parse::<f64>().unwrap().exp().to_string() + " "))
    }
    (a.clone(), res.trim().to_string())
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut res: Vec<f64> = Vec::new();
    for i in &b {
        res.push((*i as f64).ln())
    }
    (b, res)
}