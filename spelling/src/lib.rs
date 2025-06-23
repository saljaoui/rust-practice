

pub fn spell(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let mut res: String = String::new();
    add(&mut res, n as usize);
    res.trim().to_string()
}

fn add(res: &mut String, n: usize) {
    let scales = ["hundred", "thousand", "million"];
let ones = ["","one","two","three","four","five","six","seven","eight","nine","ten","eleven",
"twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen"];
let tens = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    if n < 20 {
        res.push_str(&ones[n]);
    } else if n < 100 {
        res.push_str(&tens[n / 10]);
        if n % 10 != 0 {
            res.push_str("-");
            res.push_str(&ones[n % 10]);
        }
    } else if n < 1000 {
        res.push_str(&ones[n / 100]);
        res.push_str(" ");
        res.push_str(&scales[0]);
        if n % 100 != 0 {
            res.push_str(" ");
            add(res, n % 100);
        }
    } else if n < 1000000 {
        add(res, n / 1000);
        res.push_str(" ");
        res.push_str(&scales[1]);
        if n % 1000 != 0 {
            res.push_str(" ");
            add(res, n % 1000);
        }
    } else if n == 1000000 {
        res.push_str("one ");
        res.push_str(&scales[2]);
    }
}