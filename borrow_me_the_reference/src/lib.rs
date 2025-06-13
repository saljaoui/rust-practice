pub fn delete_and_backspace(s: &mut String) {

    let mut plus = 0;
    let mut res: String = String::new();
    for i in s.chars(){

    if i != '-' && plus == 0 && i != '+' {
    res.push_str(&i.to_string());
    }

    if plus > 0 && i != '+' {
    plus -= 1
    }

    if i == '-' {
        res.pop();
    }

    if i == '+' {
        plus += 1
    }

    }
    *s = res 

}

pub fn do_operations(v: &mut [String]) {
    for equation in v {
        if equation.contains("+") {
        let split = equation.split("+").collect::<Vec<_>>();
        let result: i32 = split[0].parse::<i32>().unwrap() + split[1].parse::<i32>().unwrap();
        *equation = result.to_string();
        } else if equation.contains("-") {
        let split = equation.split("-").collect::<Vec<_>>();
        let result: i32 = split[0].parse::<i32>().unwrap() - split[1].parse::<i32>().unwrap();
        *equation = result.to_string();
        }
    }
}
