use kilnonedre_common_web::ApiError;
use uuid::Uuid;

use crate::util::string_to_uuid::svc_parse_uuid;

pub fn uuid_to_string_opt(value: &Option<Uuid>) -> Option<String> {
    value.map(|id| id.to_string())
}

pub fn batch_uuid_to_string_default(value: &Option<Vec<Uuid>>) -> Vec<String> {
    value.as_ref().map(batch_uuid_to_string).unwrap_or_default()
}

pub fn batch_uuid_to_string(value: &Vec<Uuid>) -> Vec<String> {
    value.iter().map(|id| id.to_string()).collect()
}

pub fn batch_string_to_uuid(value: &Vec<String>) -> Result<Vec<Uuid>, ApiError> {
    value.iter().map(|id| svc_parse_uuid(id)).collect()
}

pub fn batch_string_to_uuid_opt(
    value: &Option<Vec<String>>,
) -> Result<Option<Vec<Uuid>>, ApiError> {
    value.as_ref().map(batch_string_to_uuid).transpose()
}
