use crate::sort::SortStrategy;

pub struct StdSort;

impl<T: Ord> SortStrategy<T> for StdSort {
    fn sort(data: &mut [T]) {
        data.sort_unstable();
    }
}
