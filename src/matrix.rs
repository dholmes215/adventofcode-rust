//
// Copyright (c) 2025 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

type Pos = (usize, usize);

pub trait Matrix<T> {
    fn width(&self) -> usize;
    fn height(&self) -> usize;
    fn get(&self, pos: Pos) -> Option<&T>;
}

pub trait MatrixMut<T>: Matrix<T> {
    fn get_mut(&mut self, pos: Pos) -> Option<&mut T>;
    fn set(&mut self, pos: Pos, value: T);
}

struct SliceMatrixView<'data, T> {
    data: &'data [T],
    width: usize,
    height: usize,
}

impl<'data, T> SliceMatrixView<'data, T> {
    pub fn new(data: &'data [T], width: usize, height: usize) -> Self {
        Self { data, width, height }
    }
}

impl <'data, T> Matrix<T> for SliceMatrixView<'data, T> {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn get(&self, pos: Pos) -> Option<&T> {
        self.data.get(pos.0 + pos.1 * self.width)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_view_get() {
        let data = [1, 2, 3, 4];
        let view = data.matrix_view(2, 2);
        assert_eq!(view.get((0, 0)), Some(&1));
        assert_eq!(view.get((1, 0)), Some(&2));
        assert_eq!(view.get((0, 1)), Some(&3));
        assert_eq!(view.get((1, 1)), Some(&4));
    }
}