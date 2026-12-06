use std::mem;

pub trait Iterate: Sized {
    fn iterate<F: FnMut(&Self) -> Self>(self, next: F) -> Iterated<Self, F>;
}

impl<T> Iterate for T {
    fn iterate<F: FnMut(&Self) -> Self>(self, next: F) -> Iterated<Self, F> {
        Iterated { value: self, next }
    }
}

pub struct Iterated<T, F> {
    value: T,
    next: F,
}

impl<T, F: FnMut(&T) -> T> Iterator for Iterated<T, F> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let next = (self.next)(&self.value);
        Some(mem::replace(&mut self.value, next))
    }
}
