pub fn number_logic(num: u32) -> bool {
    let len = num.to_string();
    let mut res: u32 = 0;
    println!("{:?}", res);
    for i in len.chars() {
        println!("res {:?}", i);
        res += i.to_digit(10).unwrap().pow(len.len() as u32);
    }
    println!("res {:?}", res);
    println!("len {:?}", len.len());
    println!("num {:?}", num);
    res == num
}