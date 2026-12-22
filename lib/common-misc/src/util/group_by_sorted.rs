use std::collections::HashMap;
use std::hash::Hash;

pub fn group_by_sorted<T, K, S, FKey, FSort>(
    items: &[T],
    key_fn: FKey,
    sort_fn: FSort,
) -> HashMap<K, Vec<T>>
where
    T: Clone,
    K: Eq + Hash,
    S: Ord,
    FKey: Fn(&T) -> K,
    FSort: Fn(&T) -> S,
{
    group_by_sorted_with(items, key_fn, sort_fn, T::clone)
}

pub fn group_by_sorted_with<T, K, V, S, FKey, FSort, FValue>(
    items: &[T],
    key_fn: FKey,
    sort_fn: FSort,
    value_fn: FValue,
) -> HashMap<K, Vec<V>>
where
    K: Eq + Hash,
    S: Ord,
    FKey: Fn(&T) -> K,
    FSort: Fn(&T) -> S,
    FValue: Fn(&T) -> V,
{
    let mut map: HashMap<K, Vec<(S, V)>> = HashMap::new();

    for item in items {
        let key = key_fn(item);
        let sort = sort_fn(item);
        let value = value_fn(item);

        map.entry(key).or_default().push((sort, value));
    }

    map.into_iter()
        .map(|(key, mut items)| {
            items.sort_by(|a, b| a.0.cmp(&b.0));

            let values = items.into_iter().map(|(_, value)| value).collect();

            (key, values)
        })
        .collect()
}
