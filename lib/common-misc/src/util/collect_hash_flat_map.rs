use std::collections::HashMap;

pub fn collect_hash_flat_map<K, V, R, I, F>(values: &HashMap<K, V>, mapper: F) -> Vec<R>
where
    K: Clone,
    V: Clone,
    I: IntoIterator<Item = R>,
    F: Fn(K, V) -> I,
{
    values
        .iter()
        .flat_map(|(k, v)| mapper(k.clone(), v.clone()))
        .collect()
}

pub fn try_collect_hash_flat_map<K, V, R, I, E, F>(
    values: &HashMap<K, V>,
    mapper: F,
) -> Result<Vec<R>, E>
where
    K: Clone,
    V: Clone,
    I: IntoIterator<Item = R>,
    F: Fn(K, V) -> Result<I, E>,
{
    let mut result = Vec::new();

    for (k, v) in values {
        result.extend(mapper(k.clone(), v.clone())?);
    }

    Ok(result)
}

pub fn collect_hash_flat_map_opt<K, V, R, I, F>(
    values: &Option<HashMap<K, V>>,
    mapper: F,
) -> Option<Vec<R>>
where
    K: Clone,
    V: Clone,
    I: IntoIterator<Item = R>,
    F: Fn(K, V) -> I,
{
    values
        .as_ref()
        .map(|values| collect_hash_flat_map(values, mapper))
}

pub fn try_collect_hash_flat_map_opt<K, V, R, I, E, F>(
    values: &Option<HashMap<K, V>>,
    mapper: F,
) -> Result<Option<Vec<R>>, E>
where
    K: Clone,
    V: Clone,
    I: IntoIterator<Item = R>,
    F: Fn(K, V) -> Result<I, E>,
{
    values
        .as_ref()
        .map(|values| try_collect_hash_flat_map(values, mapper))
        .transpose()
}

pub fn collect_hash_flat_map_opt_default<K, V, R, I, F>(
    values: &Option<HashMap<K, V>>,
    mapper: F,
) -> Vec<R>
where
    K: Clone,
    V: Clone,
    I: IntoIterator<Item = R>,
    F: Fn(K, V) -> I,
{
    collect_hash_flat_map_opt(values, mapper).unwrap_or_default()
}

pub fn try_collect_hash_flat_map_opt_default<K, V, R, I, E, F>(
    values: &Option<HashMap<K, V>>,
    mapper: F,
) -> Result<Vec<R>, E>
where
    K: Clone,
    V: Clone,
    I: IntoIterator<Item = R>,
    F: Fn(K, V) -> Result<I, E>,
{
    match values {
        Some(values) => try_collect_hash_flat_map(values, mapper),
        None => Ok(Vec::new()),
    }
}
