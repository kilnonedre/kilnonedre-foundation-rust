use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::CommonSnap;

/// 账户快照
#[derive(Serialize, ToSchema, Clone, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CrmAccountRoleSnap {
    /// 快照
    #[serde(flatten)]
    pub meta: CommonSnap,

    /// 名称
    #[schema(example = "username")]
    pub name: String,

    /// 标识符
    #[schema(example = "example")]
    pub code: String,
}
