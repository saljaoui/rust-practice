use lalgebra_scalar::*;

#[derive(Debug, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

// pub trait Scalar: Sized {
// 	type Item;
//     fn identity(n: usize) -> Self::Item;
// }

impl <T: Scalar<Item = T> + std::fmt::Debug> Matrix<T> {
	pub fn new() -> Matrix<T> {
        Self ( vec![vec![]] )
	}

	pub fn zero(row: usize, col: usize) -> Matrix<T> {
        let mut res = vec![];
        for _i in 0..row {
            let mut vec = vec![];
            for _s in 0..col {
                    vec.push(T::zero())
            }
            res.push(vec)
        }
        Matrix ( res )
	}

	pub fn identity(n: usize) -> Matrix<T> {
        let mut res = vec![];
        for i in 0..n {
            let mut vec = vec![];
            for s in 0..n {
                if s == i {
                    vec.push(T::one())
                } else {
                    vec.push(T::zero())
                }
            }
            res.push(vec)
        }
        Matrix ( res )
	}
}