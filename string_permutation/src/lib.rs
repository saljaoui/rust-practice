pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut res = String::new();
    res = s2.to_string();
    println!("{:?}", res);

    for i1 in s1.chars() {
        res = romove(res, i1)
    }

    println!("{:?}", res);
    if res.len() == 0 {
     return   true;
    }
false

}


fn romove(res: String, charcter: char) -> String {
    let mut res2 = String::new();
    let mut just_one = false;
    for i1 in res.chars() {
        if i1 != charcter || just_one {
            res2.push(i1);
        } else {
            just_one = true
        }
    }
    res2
}