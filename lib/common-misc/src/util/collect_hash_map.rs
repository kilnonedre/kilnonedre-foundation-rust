use std::{collections::HashMap, hash::Hash};

pub fn collect_hash_map<T, K, V, F>(values: &Vec<T>, mapper: F) -> HashMap<K, V>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(T) -> (K, V),
{
    values.iter().cloned().map(mapper).collect()
}

pub fn try_collect_hash_map<T, K, V, E, F>(values: &Vec<T>, mapper: F) -> Result<HashMap<K, V>, E>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(T) -> Result<(K, V), E>,
{
    values.iter().cloned().map(mapper).collect()
}

pub fn collect_hash_map_opt<T, K, V, F>(values: &Option<Vec<T>>, mapper: F) -> Option<HashMap<K, V>>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(T) -> (K, V),
{
    values
        .as_ref()
        .map(|values| values.iter().cloned().map(mapper).collect())
}

pub fn try_collect_hash_map_opt<T, K, V, E, F>(
    values: &Option<Vec<T>>,
    mapper: F,
) -> Result<Option<HashMap<K, V>>, E>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(T) -> Result<(K, V), E>,
{
    values
        .as_ref()
        .map(|values| values.iter().cloned().map(mapper).collect())
        .transpose()
}

pub fn collect_hash_map_opt_default<T, K, V, F>(values: &Option<Vec<T>>, mapper: F) -> HashMap<K, V>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(T) -> (K, V),
{
    values
        .as_ref()
        .map(|values| values.iter().cloned().map(mapper).collect())
        .unwrap_or_default()
}

pub fn try_collect_hash_map_opt_default<T, K, V, E, F>(
    values: &Option<Vec<T>>,
    mapper: F,
) -> Result<HashMap<K, V>, E>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(T) -> Result<(K, V), E>,
{
    match values {
        Some(values) => values.iter().cloned().map(mapper).collect(),
        None => Ok(HashMap::new()),
    }
}
