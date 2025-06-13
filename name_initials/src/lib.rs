pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut res: Vec<String> = Vec::new(); 
    for n in names {
        let s = n.split(' ').collect::<Vec<_>>();
        let mut m1 =  s[0].chars().collect::<Vec<char>>()[0].to_string().to_uppercase() + ".";
        let mut m2 =  s[1].chars().collect::<Vec<char>>()[0].to_string().to_uppercase() + ".";
        res.push(m1 + " " + &m2);
    }
    res
}