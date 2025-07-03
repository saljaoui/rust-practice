#[derive(Debug, Clone)]
pub struct Person<'s>{
	pub name: &'s str,
	pub age: u8,
}

impl<'s> Person<'s> {
	pub fn new(name: &str) -> Person {
		Person {
			name: name,
			age: 0
		}
	}
}