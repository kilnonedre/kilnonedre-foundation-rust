use sea_orm::{entity::prelude::DateTimeWithTimeZone, prelude::Uuid};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::OperatorType;

#[derive(Serialize, ToSchema, Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationMetaModel {
    /// 操作人 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub operator_id: Uuid,

    /// 操作人类型
    #[schema(example = "Admin")]
    pub operator_type: OperatorType,

    /// 操作时间
    #[schema(value_type = String, format = DateTime, example = "2025-09-25T08:00:00Z")]
    pub operated_at: DateTimeWithTimeZone,
}

#[derive(Serialize, ToSchema, Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompositeOperationMetaModel {
    /// 操作人 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub operator_id: Uuid,

    /// 操作人类型
    #[schema(example = "Admin")]
    pub operator_type: OperatorType,

    /// 操作时间
    #[schema(value_type = String, format = DateTime, example = "2025-09-25T08:00:00Z")]
    pub operated_at: DateTimeWithTimeZone,
}

#[derive(Serialize, ToSchema, Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateOperationMetaModel {
    /// 操作人 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub operator_id: Uuid,

    /// 操作人类型
    #[schema(example = "Admin")]
    pub operator_type: OperatorType,

    /// 操作时间
    #[schema(value_type = String, format = DateTime, example = "2025-09-25T08:00:00Z")]
    pub operated_at: DateTimeWithTimeZone,
}
