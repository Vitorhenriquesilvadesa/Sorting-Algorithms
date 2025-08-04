use ahash::AHashMap as HashMap;
use std::hash::Hash;

use crate::sort::SortStrategy;

pub struct KeySort;

impl<T> SortStrategy<T> for KeySort
where
    T: Ord + Hash + Clone,
{
    fn sort(data: &mut [T]) {
        let mut freq_map: HashMap<&T, usize> = HashMap::new();
        for item in data.iter() {
            *freq_map.entry(item).or_insert(0) += 1;
        }

        let mut entries: Vec<(T, usize)> = freq_map
            .into_iter()
            .map(|(key_ref, count)| (key_ref.clone(), count))
            .collect();

        entries.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));

        let mut i = 0;
        for (key, count) in entries {
            data[i..i + count].fill(key);
            i += count;
        }
    }
}
