use cipher::*;

fn main() {
    println!("{:?}", cipher("1Hello 2world!", "1Svool 2dliow!"));
    println!("{:?}", cipher("1Hello 2world!", "svool"));
}


//  if c.is_ascii_alphabetic() {
                // if c.is_ascii_lowercase() {
                    // char::from(b'z' - (c as u8 - b'a'))
                // } else {
                    // char::from(b'Z' - (c as u8 - b'A'))
                // }
            // } else {
                // c
            // }