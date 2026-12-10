use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    r#enum::workflow_enum::workflow_biz_name::WorkflowBizName, CrmAggregateMerchantModel,
    CrmCompositeMerchantModel, InstanceStatus,
};

#[derive(Debug, Serialize, ToSchema, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowInstanceModel {
    /// ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 租户 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub merchant_id: Uuid,

    /// 状态
    #[schema(example = "Running")]
    pub status: InstanceStatus,

    /// 业务名称
    #[schema(example = "TradeOrder")]
    pub biz_name: WorkflowBizName,

    /// 业务 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub biz_id: Uuid,

    /// 是否可撤销
    #[schema(example = true)]
    pub can_cancel: bool,

    /// 是否可审批
    #[schema(example = true)]
    pub can_approve: bool,
}

#[derive(Debug, Serialize, ToSchema, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowCompositeInstanceModel {
    /// ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 租户
    pub merchant: CrmCompositeMerchantModel,

    /// 状态
    #[schema(example = "Running")]
    pub status: InstanceStatus,

    /// 业务名称
    #[schema(example = "TradeOrder")]
    pub biz_name: WorkflowBizName,

    /// 业务 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub biz_id: Uuid,

    /// 是否可撤销
    #[schema(example = true)]
    pub can_cancel: bool,

    /// 是否可审批
    #[schema(example = true)]
    pub can_approve: bool,
}

#[derive(Debug, Serialize, ToSchema, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowAggregateInstanceModel {
    /// ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub id: Uuid,

    /// 租户
    pub merchant: CrmAggregateMerchantModel,

    /// 状态
    #[schema(example = "Running")]
    pub status: InstanceStatus,

    /// 业务名称
    #[schema(example = "TradeOrder")]
    pub biz_name: WorkflowBizName,

    /// 业务 ID
    #[schema(example = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")]
    pub biz_id: Uuid,

    /// 是否可撤销
    #[schema(example = true)]
    pub can_cancel: bool,

    /// 是否可审批
    #[schema(example = true)]
    pub can_approve: bool,
}
