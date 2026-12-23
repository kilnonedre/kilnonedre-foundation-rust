use std::collections::HashSet;
use std::hash::Hash;

pub fn collect_set_map<T, R, F>(values: &Vec<T>, mapper: F) -> HashSet<R>
where
    T: Clone,
    R: Eq + Hash,
    F: Fn(T) -> R,
{
    values.iter().cloned().map(mapper).collect()
}

pub fn try_collect_set_map<T, R, E, F>(values: &Vec<T>, mapper: F) -> Result<HashSet<R>, E>
where
    T: Clone,
    R: Eq + Hash,
    F: Fn(T) -> Result<R, E>,
{
    values.iter().cloned().map(mapper).collect()
}

pub fn collect_set_map_opt<T, R, F>(values: &Option<Vec<T>>, mapper: F) -> Option<HashSet<R>>
where
    T: Clone,
    R: Eq + Hash,
    F: Fn(T) -> R,
{
    values
        .as_ref()
        .map(|values| collect_set_map(values, mapper))
}

pub fn try_collect_set_map_opt<T, R, E, F>(
    values: &Option<Vec<T>>,
    mapper: F,
) -> Result<Option<HashSet<R>>, E>
where
    T: Clone,
    R: Eq + Hash,
    F: Fn(T) -> Result<R, E>,
{
    values
        .as_ref()
        .map(|values| try_collect_set_map(values, mapper))
        .transpose()
}

pub fn collect_set_map_opt_default<T, R, F>(values: &Option<Vec<T>>, mapper: F) -> HashSet<R>
where
    T: Clone,
    R: Eq + Hash,
    F: Fn(T) -> R,
{
    collect_set_map_opt(values, mapper).unwrap_or_default()
}

pub fn try_collect_set_map_opt_default<T, R, E, F>(
    values: &Option<Vec<T>>,
    mapper: F,
) -> Result<HashSet<R>, E>
where
    T: Clone,
    R: Eq + Hash,
    F: Fn(T) -> Result<R, E>,
{
    Ok(try_collect_set_map_opt(values, mapper)?.unwrap_or_default())
}
