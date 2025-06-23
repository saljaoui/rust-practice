use diamond_creation::*;

fn main() {
    // println!("{:?}", get_diamond('A'));
    println!("{:?}", get_diamond('C'));
    // for line in get_diamond('C') {
        // println!("{}", line);
    // }
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_b() {
        assert_eq!(get_diamond('B'), vec![" A ", "B B", " A "]);
    }

    #[test]
    fn test_c() {
        assert_eq!(
            get_diamond('C'),
            vec!["  A  ", " B B ", "C   C", " B B ", "  A  "]
        );
    }

    #[test]
    fn test_d() {
        assert_eq!(
            get_diamond('D'),
            vec!["   A   ", "  B B  ", " C   C ", "D     D", " C   C ", "  B B  ", "   A   ",]
        );
    }
}