pub trait IsNotEmpty {
    fn is_not_empty(&self) -> bool;
}

impl<T> IsNotEmpty for [T] {
    fn is_not_empty(&self) -> bool {
        !self.is_empty()
    }
}
