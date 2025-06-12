use std::io::*;

fn main() {
    let mut s = String::new();
    let mut count = 1;

    loop {
    let ss = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    println!("{}", ss);

    stdin().read_line(&mut s);
    if s.trim() == "The letter e" {
        println!("Number of trials: {}", count);
        break
    } else {
        s.clear();
        count += 1
    }
}
}
