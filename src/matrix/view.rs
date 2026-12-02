//
// Copyright (c) 2025 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use crate::matrix::{check_bounds, Matrix, MatrixMut, Pos};
use itertools::Itertools;
use std::ops::{Index, IndexMut};

pub struct SliceMatrixView<'data, T> {
    data: &'data [T],
    width: usize,
    height: usize,
}

impl<'data, T> SliceMatrixView<'data, T> {
    pub fn new(data: &'data [T], width: usize, height: usize) -> Self {
        Self {
            data,
            width,
            height,
        }
    }
}

impl<'data, T> Matrix<T> for SliceMatrixView<'data, T> {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn get(&self, pos: Pos) -> Option<&T> {
        if check_bounds(self, pos) {
            Some(&self.data[pos.0 + pos.1 * self.width])
        } else {
            None
        }
    }
}

impl<'data, T> Index<Pos> for SliceMatrixView<'data, T> {
    type Output = T;

    fn index(&self, index: Pos) -> &T {
        self.get(index).expect("Index out of bounds")
    }
}

pub trait IntoMatrixView<'data, T> {
    fn matrix_view(&'data self, width: usize, height: usize) -> SliceMatrixView<'data, T>;
}

impl<'data, T> IntoMatrixView<'data, T> for &'data [T] {
    fn matrix_view(&'data self, width: usize, height: usize) -> SliceMatrixView<'data, T> {
        SliceMatrixView::new(self, width, height)
    }
}

pub struct SliceMatrixMutView<'data, T> {
    data: &'data mut [T],
    width: usize,
    height: usize,
}

impl<'data, T> SliceMatrixMutView<'data, T> {
    pub fn new(data: &'data mut [T], width: usize, height: usize) -> Self {
        Self {
            data,
            width,
            height,
        }
    }
}

impl<'data, T> Index<Pos> for SliceMatrixMutView<'data, T> {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        self.get(index).expect("Index out of bounds")
    }
}

impl<'data, T> IndexMut<Pos> for SliceMatrixMutView<'data, T> {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        self.get_mut(index).expect("Index out of bounds")
    }
}

impl<'data, T> Matrix<T> for SliceMatrixMutView<'data, T> {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn get(&self, pos: Pos) -> Option<&T> {
        if check_bounds(self, pos) {
            Some(&self.data[pos.0 + pos.1 * self.width])
        } else {
            None
        }
    }
}

impl<'data, T> MatrixMut<T> for SliceMatrixMutView<'data, T> {
    fn get_mut(&mut self, pos: Pos) -> Option<&mut T> {
        if check_bounds(self, pos) {
            Some(&mut self.data[pos.0 + pos.1 * self.width])
        } else {
            None
        }
    }

    fn set(&mut self, pos: Pos, value: T) {
        self.data[pos.0 + pos.1 * self.width] = value;
    }
}

pub trait IntoMatrixMutView<'data, T> {
    fn matrix_mut_view(
        &'data mut self,
        width: usize,
        height: usize,
    ) -> SliceMatrixMutView<'data, T>;
}

impl<'data, T> IntoMatrixMutView<'data, T> for &'data mut [T] {
    fn matrix_mut_view(
        &'data mut self,
        width: usize,
        height: usize,
    ) -> SliceMatrixMutView<'data, T> {
        SliceMatrixMutView::new(self, width, height)
    }
}

pub struct SubMatrixView<'base, T> {
    base: &'base dyn Matrix<T>,
    width: usize,
    height: usize,
    base_offset: (usize, usize),
}

impl<'base, T> SubMatrixView<'base, T> {
    pub fn new(
        base: &'base dyn Matrix<T>,
        width: usize,
        height: usize,
        base_x: usize,
        base_y: usize,
    ) -> Self {
        if !check_bounds(base, (base_x, base_y)) {
            panic!("Out-of-bounds base position");
        }
        if !check_bounds(base, (base_x + width - 1, base_y + height - 1)) {
            panic!("Submatrix extends beyond base matrix");
        }
        Self {
            base,
            width,
            height,
            base_offset: (base_x, base_y),
        }
    }

    fn to_base_pos(&self, pos: Pos) -> (usize, usize) {
        (pos.0 + self.base_offset.0, pos.1 + self.base_offset.1)
    }
}

impl<'base, T> Index<Pos> for SubMatrixView<'base, T> {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        &self.base[self.to_base_pos(index)]
    }
}

impl<'base, T> Matrix<T> for SubMatrixView<'base, T> {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn get(&self, pos: Pos) -> Option<&T> {
        self.base.get(self.to_base_pos(pos))
    }
}

pub trait SubMatrixExt<T>: Matrix<T> {
    fn submatrix_view(
        &self,
        width: usize,
        height: usize,
        base_x: usize,
        base_y: usize,
    ) -> SubMatrixView<'_, T>
    where
        Self: Sized,
    {
        SubMatrixView::new(self, width, height, base_x, base_y)
    }
}

impl<T, M> SubMatrixExt<T> for M where M: Matrix<T> + ?Sized {}

pub struct SubMatrixMutView<'base, T> {
    base: &'base mut dyn MatrixMut<T>,
    width: usize,
    height: usize,
    base_offset: (usize, usize),
}

impl<'base, T> SubMatrixMutView<'base, T> {
    pub fn new(
        base: &'base mut dyn MatrixMut<T>,
        width: usize,
        height: usize,
        base_x: usize,
        base_y: usize,
    ) -> Self {
        if !check_bounds(base, (base_x, base_y)) {
            panic!("Out-of-bounds base position");
        }
        if !check_bounds(base, (base_x + width - 1, base_y + height - 1)) {
            panic!("Submatrix extends beyond base matrix");
        }
        Self {
            base,
            width,
            height,
            base_offset: (base_x, base_y),
        }
    }

    fn to_base_pos(&self, pos: Pos) -> (usize, usize) {
        (pos.0 + self.base_offset.0, pos.1 + self.base_offset.1)
    }
}

impl<'base, T> Index<Pos> for SubMatrixMutView<'base, T> {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        &self.base[self.to_base_pos(index)]
    }
}

impl<'base, T> IndexMut<Pos> for SubMatrixMutView<'base, T> {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        let base_pos = self.to_base_pos(index);
        &mut self.base[base_pos]
    }
}

impl<'base, T> Matrix<T> for SubMatrixMutView<'base, T> {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn get(&self, pos: Pos) -> Option<&T> {
        self.base.get(self.to_base_pos(pos))
    }
}

impl<'base, T> MatrixMut<T> for SubMatrixMutView<'base, T> {
    fn get_mut(&mut self, pos: Pos) -> Option<&mut T> {
        self.base.get_mut(self.to_base_pos(pos))
    }

    fn set(&mut self, pos: Pos, value: T) {
        self.base.set(self.to_base_pos(pos), value);
    }
}

pub trait SubMatrixMutExt<T>: MatrixMut<T> {
    fn submatrix_mut_view(
        &mut self,
        width: usize,
        height: usize,
        base_x: usize,
        base_y: usize,
    ) -> SubMatrixMutView<'_, T>
    where
        Self: Sized,
    {
        SubMatrixMutView::new(self, width, height, base_x, base_y)
    }
}

impl<T, M> SubMatrixMutExt<T> for M where M: MatrixMut<T> + ?Sized {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_view_get() {
        let data = [1, 2, 3, 4];
        let slice = data.as_slice();
        let view = slice.matrix_view(2, 2);
        assert_eq!(view.get((0, 0)), Some(&1));
        assert_eq!(view.get((1, 0)), Some(&2));
        assert_eq!(view.get((0, 1)), Some(&3));
        assert_eq!(view.get((1, 1)), Some(&4));
        assert_eq!(view.get((2, 0)), None);
        assert_eq!(view.get((0, 2)), None);
    }

    #[test]
    fn slice_view_get_mut() {
        let mut data = [1, 2, 3, 4];
        {
            let mut slice = data.as_mut_slice();
            let mut view = slice.matrix_mut_view(2, 2);
            assert_eq!(view.get((0, 0)), Some(&1));
            assert_eq!(view.get((1, 0)), Some(&2));
            assert_eq!(view.get((0, 1)), Some(&3));
            assert_eq!(view.get((1, 1)), Some(&4));
            assert_eq!(view.get((2, 0)), None);
            assert_eq!(view.get((0, 2)), None);
            *view.get_mut((0, 0)).unwrap() = 8;
            *view.get_mut((1, 0)).unwrap() = 7;
            *view.get_mut((0, 1)).unwrap() = 6;
            *view.get_mut((1, 1)).unwrap() = 5;
        }
        assert_eq!(data, [8, 7, 6, 5]);
    }

    #[test]
    fn submatrix_view() {
        let data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let slice = data.as_slice();
        let view = slice.matrix_view(4, 3);
        let submatrix = view.submatrix_view(3, 2, 1, 1);
        assert_eq!(submatrix[(0, 0)], 6);
        assert_eq!(submatrix[(1, 0)], 7);
        assert_eq!(submatrix[(2, 0)], 8);
        assert_eq!(submatrix[(0, 1)], 10);
        assert_eq!(submatrix[(1, 1)], 11);
        assert_eq!(submatrix[(2, 1)], 12);
    }

    #[test]
    #[should_panic]
    fn submatrix_view_out_of_bounds_x() {
        let data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let slice = data.as_slice();
        let view = slice.matrix_view(4, 3);
        let _submatrix = view.submatrix_view(4, 2, 1, 1);
    }

    #[test]
    #[should_panic]
    fn submatrix_view_out_of_bounds_y() {
        let data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let slice = data.as_slice();
        let view = slice.matrix_view(4, 3);
        let _submatrix = view.submatrix_view(3, 3, 1, 1);
    }

    #[test]
    fn submatrix_mut_view() {
        let mut data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        {
            let mut slice = data.as_mut_slice();
            let mut view = slice.matrix_mut_view(4, 3);
            let mut submatrix = view.submatrix_mut_view(3, 2, 1, 1);
            assert_eq!(submatrix[(0, 0)], 6);
            assert_eq!(submatrix[(1, 0)], 7);
            assert_eq!(submatrix[(2, 0)], 8);
            assert_eq!(submatrix[(0, 1)], 10);
            assert_eq!(submatrix[(1, 1)], 11);
            assert_eq!(submatrix[(2, 1)], 12);
            submatrix[(0, 0)] = 12;
            submatrix[(1, 0)] = 11;
            submatrix[(2, 0)] = 10;
            submatrix[(0, 1)] = 8;
            submatrix[(1, 1)] = 7;
            submatrix[(2, 1)] = 6;
        }
        assert_eq!(data, [1, 2, 3, 4, 5, 12, 11, 10, 9, 8, 7, 6]);
    }
}
