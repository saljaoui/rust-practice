// pub fn initials(names: Vec<&str>) -> Vec<String> {
//     let mut res: Vec<String> = Vec::new(); 
//     for n in names {
//         let s = n.split(' ').collect::<Vec<_>>();
//         let m1 = s[0].chars().collect::<Vec<char>>()[0].to_string().to_uppercase() + ".";
//         let m2 = s[1].chars().collect::<Vec<char>>()[0].to_string().to_uppercase() + ".";
//         res.push(m1 + " " + &m2);
//     }
//     res
// }

pub fn initials(names: Vec<&str>) -> Vec<String> {
    names
        .into_iter()
        .map(|name| {
            let parts: Vec<&str> = name.split_whitespace().collect();
                format!("{}. {}.", 
                    parts[0].chars().collect::<Vec<char>>()[0].to_ascii_uppercase().to_string(),
                     parts[1].chars().collect::<Vec<char>>()[0].to_ascii_uppercase().to_string()
                    )}).collect()
}