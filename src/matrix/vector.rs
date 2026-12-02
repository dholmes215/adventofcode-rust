use std::ops::{Index, IndexMut};

pub trait Vector<T>: Index<usize, Output = T> {
    fn length(&self) -> usize;
    fn get(&self, index: usize) -> Option<&T>;
}

pub trait VectorMut<T>: Vector<T> + IndexMut<usize, Output = T> {
    fn get_mut(&mut self, index: usize) -> Option<&mut T>;
}

struct ArrayVector<T, const Length: usize> {
    array: [T; Length],
}

impl<T, const Length: usize> Index<usize> for ArrayVector<T, Length> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.array[index]
    }
}

impl<T, const Length: usize> Vector<T> for ArrayVector<T, Length> {
    fn length(&self) -> usize {
        todo!()
    }

    fn get(&self, index: usize) -> Option<&T> {
        todo!()
    }
}