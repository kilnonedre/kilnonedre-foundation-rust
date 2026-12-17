use sea_orm::entity::prelude::Json;
use serde::{de::DeserializeOwned, Serialize};

#[track_caller]
pub fn to_json<T: Serialize>(value: &T) -> Json {
    serde_json::to_value(value).expect("JSON 序列化失败")
}

#[track_caller]
pub fn to_json_opt<T: Serialize>(value: &Option<T>) -> Option<Json> {
    value
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .expect("JSON 序列化失败")
}

#[track_caller]
pub fn from_json<T: DeserializeOwned>(json: &Json) -> T {
    serde_json::from_value(json.clone()).expect("JSON 反序列化失败")
}

#[track_caller]
pub fn from_json_opt<T: DeserializeOwned>(json: &Option<Json>) -> Option<T> {
    json.as_ref()
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .expect("JSON 反序列化失败")
}

#[track_caller]
pub fn from_json_string<T: DeserializeOwned>(json: &String) -> T {
    serde_json::from_str(json).expect("JSON 反序列化失败")
}

#[track_caller]
pub fn from_json_string_opt<T: DeserializeOwned>(json: &Option<String>) -> Option<T> {
    json.as_deref()
        .map(serde_json::from_str)
        .transpose()
        .expect("JSON 反序列化失败")
}

#[track_caller]
pub fn json_to_string(json: &Json) -> String {
    serde_json::to_string(json).expect("JSON 转字符串失败")
}

#[track_caller]
pub fn json_to_string_opt(json: &Option<Json>) -> Option<String> {
    json.as_ref()
        .map(serde_json::to_string)
        .transpose()
        .expect("JSON 转字符串失败")
}

#[track_caller]
pub fn to_json_string<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("JSON 序列化失败")
}

#[track_caller]
pub fn to_json_string_opt<T: Serialize>(value: &Option<T>) -> Option<String> {
    value
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .expect("JSON 序列化失败")
}
