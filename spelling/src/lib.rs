const SCALES: [&str; 3] = ["hundred", "thousand", "million"];
const ONES: [&str; 20] = ["","one","two","three","four","five","six","seven","eight","nine","ten","eleven",
"twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

pub fn spell(n: u64) -> String {
    let mut res: String = String::new();
    if n == 0 {
        return "zero".to_string();
    }
    if n < 20 {
        add(&mut res, n as usize);
    } else if n < 100 {
        add(&mut res, n as usize);
    } else if n < 1000 {
        res.push_str(&ONES[(n / 100) as usize]);
        res.push_str(" ");
        res.push_str(&SCALES[0]);
        if n % 100 != 0 {
            res.push_str(" ");
            add(&mut res, (n % 100) as usize);
        }
    } else if n < 1000000 {
        if n >= 100000 {
            add(&mut res, (n / 1000) as usize);
            res.push_str(" ");
            res.push_str(&SCALES[1]);
        } else if n >= 20000 {
            res.push_str(&TENS[(n / 10000) as usize]);
            if (n / 1000) % 10 != 0 {
                res.push_str("-");
                res.push_str(&ONES[((n / 1000) % 10) as usize]);
            }
            res.push_str(" ");
            res.push_str(&SCALES[1]);
        } else {
            res.push_str(&ONES[(n / 1000) as usize]);
            res.push_str(" ");
            res.push_str(&SCALES[1]);
        }
        if n % 1000 != 0 {
            res.push_str(" ");
            add(&mut res, (n % 1000) as usize);
        }
    } else if n == 1000000 {
        res.push_str("one ");
        res.push_str(&SCALES[2]);
    }
    res.trim().to_string()
}

fn add(res: &mut String, n: usize) {
    if n < 20 {
        res.push_str(&ONES[n]);
    } else if n < 100 {
        res.push_str(&TENS[n / 10]);
        if n % 10 != 0 {
            res.push_str("-");
            res.push_str(&ONES[n % 10]);
        }
    } else if n < 1000 {
        res.push_str(&ONES[n / 100]);
        res.push_str(" ");
        res.push_str(&SCALES[0]);
        if n % 100 != 0 {
            res.push_str(" ");
            add(res, n % 100);
        }
    }
}