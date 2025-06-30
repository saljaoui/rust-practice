#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

use std::ops::Add;

impl<T:Scalar + std::fmt::Debug + Clone + std::ops::Mul<Output = T> + std::ops::Add<Output = T>>  Add for Vector<T> {

    type Output = Option<Vector<T>>;

    fn add(self, other: Self) -> Self::Output {
        if self.0.len() != other.0.len() {
            return None;
        }
        // println!("{:?}", other);
        // println!("{:?}", self);
        let mut res: Vector<T> = Vector(vec![]);

        for i in 0..self.0.len() {
            res.0.push(self.0[i].clone() + other.0[i].clone());
        }
        println!("{:?}", res);

        Some(res)
    }
}


impl<T: Scalar + std::ops::Mul + Default+ std::ops::AddAssign<<T as std::ops::Mul>::Output> + Clone> Vector<T> {

   

	pub fn new() -> Self {
        Self(
            vec![]
        )
	}

	pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len() != other.0.len() {
            return None;
        }
        let mut res = T::default();

        for i in 0..self.0.len() {
        res += self.0[i].clone() * other.0[i].clone();
        }
        Some(res)
        // None
	}
}

pub trait Scalar: Sized {
	type Item;
}

impl Scalar for i64 {
    type Item = i64;
}
