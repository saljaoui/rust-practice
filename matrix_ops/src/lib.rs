pub use lalgebra_scalar::*;
use std::ops::*;

#[derive(Debug, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl <T: Scalar<Item = T> + std::fmt::Debug> Matrix<T> {
	pub fn new() -> Matrix<T> {
        Self ( vec![vec![]] )
	}
}

impl<T: std::fmt::Debug + Scalar<Item = T>+ Clone + Add<Output = T>> Add for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn add(self, other: Self) -> Option<Matrix<T>> {

        if self.0[0].len() != other.0[0].len() { return None; }
        else if self.0[1].len() != other.0[1].len() { return None; }
        let mut res = vec![];
        for i in 0..self.0.len() {
            let mut vec = vec![];
        for s in 0..self.0[0].len() {
            vec.push(self.0[i][s].clone() + other.0[i][s].clone())
        }
        res.push(vec)
        }

       Some(Matrix(res))
    }
}

impl<T: std::fmt::Debug + Scalar<Item = T>+ Clone + Sub<Output = T>> Sub for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn sub(self, other: Self) -> Option<Matrix<T>> {

        if self.0[0].len() != other.0[0].len() { return None; }
        else if self.0[1].len() != other.0[1].len() { return None; }
        let mut res = vec![];
        for i in 0..self.0.len() {
            let mut vec = vec![];
        for s in 0..self.0[0].len() {
            vec.push(self.0[i][s].clone() - other.0[i][s].clone())
        }
        res.push(vec)
        }


       Some(Matrix(res))
    }
}
