use std::collections::HashMap;

pub fn collect_hash_map<K, V, R, F>(values: &HashMap<K, V>, mapper: F) -> Vec<R>
where
    K: Clone,
    V: Clone,
    F: Fn(K, V) -> R,
{
    values
        .iter()
        .map(|(k, v)| mapper(k.clone(), v.clone()))
        .collect()
}

pub fn try_collect_hash_map<K, V, R, E, F>(values: &HashMap<K, V>, mapper: F) -> Result<Vec<R>, E>
where
    K: Clone,
    V: Clone,
    F: Fn(K, V) -> Result<R, E>,
{
    values
        .iter()
        .map(|(k, v)| mapper(k.clone(), v.clone()))
        .collect()
}

pub fn collect_hash_map_opt<K, V, R, F>(values: &Option<HashMap<K, V>>, mapper: F) -> Option<Vec<R>>
where
    K: Clone,
    V: Clone,
    F: Fn(K, V) -> R,
{
    values
        .as_ref()
        .map(|values| collect_hash_map(values, mapper))
}

pub fn try_collect_hash_map_opt<K, V, R, E, F>(
    values: &Option<HashMap<K, V>>,
    mapper: F,
) -> Result<Option<Vec<R>>, E>
where
    K: Clone,
    V: Clone,
    F: Fn(K, V) -> Result<R, E>,
{
    values
        .as_ref()
        .map(|values| try_collect_hash_map(values, mapper))
        .transpose()
}

pub fn collect_hash_map_opt_default<K, V, R, F>(values: &Option<HashMap<K, V>>, mapper: F) -> Vec<R>
where
    K: Clone,
    V: Clone,
    F: Fn(K, V) -> R,
{
    collect_hash_map_opt(values, mapper).unwrap_or_default()
}

pub fn try_collect_hash_map_opt_default<K, V, R, E, F>(
    values: &Option<HashMap<K, V>>,
    mapper: F,
) -> Result<Vec<R>, E>
where
    K: Clone,
    V: Clone,
    F: Fn(K, V) -> Result<R, E>,
{
    match values {
        Some(values) => try_collect_hash_map(values, mapper),
        None => Ok(Vec::new()),
    }
}
