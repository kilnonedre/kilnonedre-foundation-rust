use std::future::Future;

pub fn map_opt<T, R, F>(value: Option<T>, mapper: F) -> Option<R>
where
    F: FnOnce(T) -> R,
{
    value.map(mapper)
}

pub fn try_map_opt<T, R, E, F>(value: Option<T>, mapper: F) -> Result<Option<R>, E>
where
    F: FnOnce(T) -> Result<R, E>,
{
    value.map(mapper).transpose()
}

pub async fn map_opt_async<T, R, F, Fut>(value: Option<T>, mapper: F) -> Option<R>
where
    F: FnOnce(T) -> Fut,
    Fut: Future<Output = R>,
{
    match value {
        Some(value) => Some(mapper(value).await),
        None => None,
    }
}

pub async fn try_map_opt_async<T, R, E, F, Fut>(value: Option<T>, mapper: F) -> Result<Option<R>, E>
where
    F: FnOnce(T) -> Fut,
    Fut: Future<Output = Result<R, E>>,
{
    match value {
        Some(value) => mapper(value).await.map(Some),
        None => Ok(None),
    }
}
