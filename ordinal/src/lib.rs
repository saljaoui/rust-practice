pub fn num_to_ordinal(x: u32) -> String {
    let mut num:u32 = x;
    if x > 3 && x < 21 {
        return format!("{}th", x);
    }
    num = num % 10;
   
    match num {
        1 => {
            return format!("{}st", x);
        },
        2 => {
            return format!("{}nd", x);
        },
        3 => {
            return format!("{}rd", x);
        },
        4..=10 => {
            return format!("{}th", x);
        },
        _ =>  return format!("{}th", x);
    }

    return format!("{}th", x);
}