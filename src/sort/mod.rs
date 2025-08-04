pub mod key_sort;
pub mod std_sort_unstable;

use std::marker::PhantomData;

pub trait SortStrategy<T>
where
    T: PartialOrd + Ord,
{
    fn sort(data: &mut [T]);
}

pub struct Sorter<S> {
    _phantom: PhantomData<S>,
}

impl<S> Sorter<S> {
    pub fn sort<T, I>(input: I) -> Vec<T>
    where
        I: Into<Vec<T>>,
        S: SortStrategy<T>,
        T: PartialOrd + Ord,
    {
        let mut data = input.into();
        S::sort(&mut data);
        data
    }
}
