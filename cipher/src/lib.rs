#[derive(Debug, PartialEq)]
pub struct CipherError {
   pub expected: String
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {

    let mut res: String = String::new();

    if original == "" || ciphered == "" {
         return Err(CipherError { expected: "".to_string() });
    }

    for o in original.chars() {
        if o.is_ascii_alphabetic() {
            if o.is_ascii_lowercase() {
                    res.push(char::from(b'z' - (o as u8 - b'a')))
                } else {
                     res.push(char::from(b'Z' - (o as u8 - b'A')))
                }
        } else {
            res.push(o)
        }
    }
    if res != ciphered {
        return Err(CipherError { expected: ciphered.to_string() });
    }
    // println!("{:?}", res);
    Ok(())
}