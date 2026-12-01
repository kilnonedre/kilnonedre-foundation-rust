use sea_orm::prelude::Uuid;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{CrmAggregateMerchantModel, CrmCompositeMerchantModel};

#[derive(Serialize, ToSchema, Clone, Default, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmAccountRoleModel {
    /// ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 租户 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub merchant_id: Uuid,

    /// 名称
    #[schema(example = "username")]
    pub name: String,

    /// 识符
    #[schema(example = "example")]
    pub code: String,
}

#[derive(Serialize, ToSchema, Clone, Default, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmCompositeAccountRoleModel {
    /// 用户 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 租户
    pub merchant: CrmCompositeMerchantModel,

    /// 名称
    #[schema(example = "username")]
    pub name: String,

    /// 识符
    #[schema(example = "example")]
    pub code: String,
}

#[derive(Serialize, ToSchema, Clone, Default, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmAggregateAccountRoleModel {
    /// 用户 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 租户
    pub merchant: CrmAggregateMerchantModel,

    /// 名称
    #[schema(example = "username")]
    pub name: String,

    /// 识符
    #[schema(example = "example")]
    pub code: String,
}
