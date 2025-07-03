pub use lalgebra_scalar::*;
// pub use matrix_ops::*;
use std::ops::*;

#[derive(Debug, PartialEq, Clone)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl <T: Scalar<Item = T> + std::fmt::Debug> Matrix<T> {
	pub fn new() -> Matrix<T> {
        Self ( vec![vec![]] )
	}
}

impl<T:Clone> Matrix<T> {
	pub fn number_of_cols(&self) -> usize {
        self.0[0].len()
	}

	pub fn number_of_rows(&self) -> usize {
        self.0.len()
	}

	pub fn row(&self, n: usize) -> Vec<T> {
        vec![self.0[n][0].clone(), self.0[n][1].clone()]
	}

	pub fn col(&self, n: usize) -> Vec<T> {
         vec![self.0[0][n].clone(), self.0[1][n].clone()]
	}
}

impl<T: Clone + std::ops::Mul<Output = T> + std::ops::Add<Output = T>> Mul for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn mul(self, rhs: Self) -> Option<Matrix<T>> {

         if self.0[0].len() != rhs.0[0].len() { return None; }
        else if self.0[1].len() != rhs.0[1].len() { return None; }

        let a = self.0[0][0].clone();
        let c = self.0[1][0].clone();
        let b = self.0[0][1].clone();
        let d = self.0[1][1].clone();

        let e = rhs.0[0][0].clone();
        let f = rhs.0[0][1].clone();
        let g = rhs.0[1][0].clone();
        let h = rhs.0[1][1].clone();

        Some(Matrix(vec![vec![a.clone()*e.clone() + b.clone()*g.clone(), a*f.clone() + b*h.clone()],vec![c.clone()*e + d.clone()*g, c*f + d*h]]))
    }

}