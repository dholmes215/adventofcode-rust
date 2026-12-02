//
// Copyright (c) 2025 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use crate::matrix::view::{SubMatrixExt, SubMatrixView};
use crate::matrix::{Matrix, MatrixMut};
use itertools::Itertools;

pub trait MatrixMutRref<T> {
    fn is_ref(&self) -> bool;
    fn transform_to_ref(&mut self) -> ();
    fn is_rref(&self) -> bool;
    fn transform_to_rref(&mut self) -> ();
}

fn ref_trim<T: PartialEq<i32>>(matrix: &impl Matrix<T>) -> Option<SubMatrixView<T>> {
    // Identify columns on the left that are all zero
    let column_all_zero = |x| (0..matrix.height()).all(|y| matrix[(x, y)] == 0);
    let first_nonzero_column = (0..matrix.width()).find(|&x| !column_all_zero(x));
    if first_nonzero_column.is_none() {
        return None;
    }
    let first_nonzero_column = first_nonzero_column.unwrap();

    // Identify rows on the bottom that are all zero
    let row_all_zero = |y| (0..matrix.width()).all(|x| matrix[(x, y)] == 0);
    let last_nonzero_row = (0..matrix.height()).rfind(|&y| !row_all_zero(y));
    if last_nonzero_row.is_none() {
        return None;
    }
    let last_nonzero_row = last_nonzero_row.unwrap();

    Some(matrix.submatrix_view(
        matrix.width() - first_nonzero_column,
        last_nonzero_row + 1,
        first_nonzero_column,
        0,
    ))
}

fn is_ref_trimmed<T: PartialEq<i32>>(matrix: &impl Matrix<T>) -> bool {
    // Precondition: matrix is already trimmed
    // TODO: assert that?
    
    for y1 in 0..matrix.height() - 1 {
        let y2 = y1 + 1;
    }

    todo!()
}

impl<T: PartialEq<i32>, U: Matrix<T, Output = T>> MatrixMutRref<T> for U {
    fn is_ref(&self) -> bool {
        match ref_trim(self) {
            None => true,
            Some(trimmed) => is_ref_trimmed(&trimmed),
        }
    }

    fn transform_to_ref(&mut self) -> () {
        todo!()
    }

    fn is_rref(&self) -> bool {
        todo!()
    }

    fn transform_to_rref(&mut self) -> () {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::matrix::view::IntoMatrixView;
    use super::*;

    #[test]
    fn ref_trim_test() {
        let data = [0, 1, 2, 0, 0, 3, 0, 0, 0];
        let slice = data.as_slice();
        let view = slice.matrix_view(3, 3);
        let trimmed = ref_trim(&view).unwrap();
        assert_eq!(trimmed.width(), 2);
        assert_eq!(trimmed.height(), 2);
        assert_eq!(trimmed[(0, 0)], 1);
        assert_eq!(trimmed[(1, 0)], 2);
        assert_eq!(trimmed[(0, 1)], 0);
        assert_eq!(trimmed[(1, 1)], 3);
    }

    #[test]
    fn ref_trim_full() {
        let data = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        let slice = data.as_slice();
        let view = slice.matrix_view(3, 3);
        let trimmed = ref_trim(&view).unwrap();
        assert_eq!(trimmed.width(), 3);
        assert_eq!(trimmed.height(), 3);
        assert_eq!(trimmed[(0, 0)], 1);
        assert_eq!(trimmed[(1, 0)], 2);
        assert_eq!(trimmed[(2, 0)], 3);
        assert_eq!(trimmed[(0, 1)], 4);
        assert_eq!(trimmed[(1, 1)], 5);
        assert_eq!(trimmed[(2, 1)], 6);
        assert_eq!(trimmed[(0, 2)], 7);
        assert_eq!(trimmed[(1, 2)], 8);
        assert_eq!(trimmed[(2, 2)], 9);
    }

    #[test]
    fn ref_trim_empty() {
        let data = [0, 0, 0, 0, 0, 0, 0, 0, 0];
        let slice = data.as_slice();
        let view = slice.matrix_view(3, 3);
        assert!(ref_trim(&view).is_none());
    }

}