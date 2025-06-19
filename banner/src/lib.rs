use std::{collections::HashMap, num::ParseFloatError};

#[derive(Debug)]
pub struct Flag<'a> {
    short_hand: String,
    long_hand: String,
    desc: &'a str
}

impl<'a> Flag<'a>{
    pub fn opt_flag(name: &'a str, d: &'a str) -> Self {
        Self {
            short_hand: format!("-{}", name.chars().next().unwrap()),
            long_hand: format!("--{}", name),
            desc: d
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

#[derive(Debug)]
pub struct FlagsHandler {
    pub flags: HashMap<String, Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        self.flags.entry(flag.short_hand).or_insert(func);
        self.flags.entry(flag.long_hand).or_insert(func);

    }

    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        let func = self.flags[input];
        let my_result: Result<String, ParseFloatError> = func(argv[0], argv[1]);
        match my_result {
    Ok(value) => Ok(value),
    Err(_) => Err("invalid float literal".to_string()),
}
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    Ok((a.parse::<f64>()? / b.parse::<f64>()?).to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    Ok((a.parse::<f64>()? % b.parse::<f64>()?).to_string())
}






















// pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

// pub struct FlagsHandler {
    // pub flags: HashMap<String, Callback>,
// }
// 
// impl FlagsHandler {
    // pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        // self.flags.insert(flag.short_hand, func);
        // self.flags.insert(flag.long_hand, func);
    // }
// 
    // pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        // let f = self.flags[input];
        // f(argv[0], argv[1]).map_err(|e| e.to_string())
    // }
// }
// 
// pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    // Ok((a.parse::<f64>()? / b.parse::<f64>()?).to_string())
// }
// 
// pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    // Ok((a.parse::<f64>()? % b.parse::<f64>()?).to_string())
// }