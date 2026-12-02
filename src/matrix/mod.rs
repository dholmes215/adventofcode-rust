//
// Copyright (c) 2025 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

mod rref;
mod view;
mod vector;

use std::ops::{Index, IndexMut};

type Pos = (usize, usize);

pub trait Matrix<T>: Index<Pos, Output = T> {
    fn width(&self) -> usize;
    fn height(&self) -> usize;
    fn get(&self, pos: Pos) -> Option<&T>;
}

pub trait MatrixMut<T>: Matrix<T> + IndexMut<Pos, Output = T> {
    fn get_mut(&mut self, pos: Pos) -> Option<&mut T>;
    fn set(&mut self, pos: Pos, value: T);
    fn swap_rows(&mut self, y1: usize, y2: usize) {
        if y1 >= self.height() || y2 >= self.height() {
            panic!("Invalid row index");
        }
        if y1 == y2 {
            // Swapping a row with itself does nothing
            return;
        }
        for col in 0..self.width() {
            assert_ne!(&self[(col, y1)] as *const _, &self[(col, y2)] as *const _);
            unsafe {
                std::ptr::swap(&mut self[(col, y1)], &mut self[(col, y2)]);
            }
        }
    }
}

fn check_bounds<T>(matrix: &(impl Matrix<T> + ?Sized), pos: Pos) -> bool {
    pos.0 < matrix.width() && pos.1 < matrix.height()
}

#[cfg(test)]
mod tests {
    use crate::matrix::view::IntoMatrixMutView;
    use super::*;

    #[test]
    fn swap_rows() {
        let mut data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        {
            let mut slice = data.as_mut_slice();
            let mut view = slice.matrix_mut_view(3, 4);
            view.swap_rows(0, 2);
        }
        assert_eq!(data, [7, 8, 9, 4, 5, 6, 1, 2, 3, 10, 11, 12]);
    }
}
