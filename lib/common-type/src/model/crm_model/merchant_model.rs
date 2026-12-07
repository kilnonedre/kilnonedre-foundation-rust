use sea_orm::prelude::Uuid;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{AggregateOperationMetaModel, CompositeOperationMetaModel, OperationMetaModel};

#[derive(Serialize, ToSchema, Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmMerchantModel {
    /// 唯一标识符
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 名称
    #[schema(example = "xxxxxxxxxx")]
    pub name: String,

    /// 编码
    #[schema(example = "xxxxxxxxxx")]
    pub code: String,

    /// 证件号码
    #[schema(example = "xxxxxxxx")]
    pub license_no: Option<String>,

    /// Logo ID
    #[schema(example = "xxxxxxxx")]
    pub logo_id: Option<Uuid>,

    pub created_by: OperationMetaModel,

    pub updated_by: Option<OperationMetaModel>,
}

#[derive(Serialize, ToSchema, Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmCompositeMerchantModel {
    /// 唯一标识符
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 名称
    #[schema(example = "xxxxxxxxxx")]
    pub name: String,

    /// 编码
    #[schema(example = "xxxxxxxxxx")]
    pub code: String,

    /// 证件号码
    #[schema(example = "xxxxxxxx")]
    pub license_no: Option<String>,

    /// Logo ID
    #[schema(example = "xxxxxxxx")]
    pub logo_id: Option<Uuid>,

    pub created_by: CompositeOperationMetaModel,

    pub updated_by: Option<CompositeOperationMetaModel>,
}

#[derive(Serialize, ToSchema, Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmAggregateMerchantModel {
    /// 唯一标识符
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 名称
    #[schema(example = "xxxxxxxxxx")]
    pub name: String,

    /// 编码
    #[schema(example = "xxxxxxxxxx")]
    pub code: String,

    /// 证件号码
    #[schema(example = "xxxxxxxx")]
    pub license_no: Option<String>,

    /// Logo ID
    #[schema(example = "xxxxxxxx")]
    pub logo_id: Option<Uuid>,

    pub created_by: AggregateOperationMetaModel,

    pub updated_by: Option<AggregateOperationMetaModel>,
}
