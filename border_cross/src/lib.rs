#[allow(dead_code)]
pub struct Car<'s> {
	pub plate_nbr: &'s str,
	pub model: &'s str,
	pub horse_power: u32,
	pub year: u32,
}

#[allow(dead_code)]
pub struct Truck<'s> {
	pub plate_nbr: &'s str,
	pub model: &'s str,
	pub horse_power: u32,
	pub year: u32,
	pub load_tons: u32,
}
use std::fmt::Debug;

pub trait Vehicle {
    fn model(&self) -> &str;
    fn year(&self) -> u32;
}

impl Vehicle for Truck<'_> {
    fn model(&self) -> &str {
        self.model
    }

    fn year(&self) -> u32 {
        self.year
    }
}

impl Vehicle for Car<'_> {
    fn model(&self) -> &str {
        self.model
    }

    fn year(&self) -> u32 {
        self.year
    }
}

pub fn all_models(list: Vec<&dyn Vehicle>) -> Vec<&str> {
    let mut res:Vec<&str> = vec![];
    for l in list {
        res.push(l.model())
    }
    res
}