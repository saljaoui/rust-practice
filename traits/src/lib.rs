use std::fmt;

#[derive(Debug)]
pub struct Player {
	pub name: String,
	pub strength: f64,
	pub score: i32,
	pub money: i32,
	pub weapons: Vec<String>,
}

#[derive(Debug)]
pub struct Fruit {
	pub weight_in_kg: f64,
}

#[derive(Debug)]
pub struct Meat {
	pub weight_in_kg: f64,
	pub fat_content: f64,
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\nStrength: {}, Score: {}, Money: {}\nWeapons: {:?}", self.name, self.strength, self.score, self.money, self.weapons)
    }
}

impl Player {
    pub fn eat<T: Food>(&mut self, food: T) {
        self.strength += food.gives();
    }
}

pub trait Food {
	fn gives(&self) -> f64;
}

impl Food for Fruit {
    fn gives(&self) -> f64 {
        // println!("{:?}", );
        self.weight_in_kg * 4.0
    }
}

impl Food for Meat {
    fn gives(&self) -> f64 {
        let fat = (self.weight_in_kg * self.fat_content) ;
        let protein = (self.weight_in_kg - fat) * 4.0; 

        fat * 9.0 + protein
    }
}