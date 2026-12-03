use std::collections::HashMap;

pub fn collect_nested_hash_map_keys<K1, K2, V>(values: &HashMap<K1, HashMap<K2, V>>) -> Vec<K2>
where
    K2: Clone,
{
    values
        .values()
        .flat_map(|values| values.keys().cloned())
        .collect()
}
