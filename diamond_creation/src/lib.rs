pub fn get_diamond(c: char) -> Vec<String> {
let mut res: Vec<String> = vec![];
// let mut string: String = String::new();

let mut space = c as usize - 'A' as usize;
let mut conter_space = 0;

println!("{:?}", space);

for i in 'A'..=c {
    let mut string: String = String::new();
    // println!("{:?}", i);

    push_space(&mut string, space);
    string.push(i);
    if conter_space > 0 {
    push_space(&mut string, conter_space);
    string.push(i);
    conter_space += 1
    }
    push_space(&mut string, space);
    res.push(string);

    if space > 0 {
        space -= 1;
    }
    conter_space += 1
}

for i in (0..res.len()-1).rev() {
    println!("{:?}", i);
    res.push(res[i].clone());
}

res
}

fn push_space(string: &mut String, space: usize) {
    for _s in 0..space {
        string.push(' ');
    }
}