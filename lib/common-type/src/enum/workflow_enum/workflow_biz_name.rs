use std::str::FromStr;

use kilnonedre_common_grpc::{util::error::grpc_err_internal_msg, workflow::GrpcWorkflowBizName};
use kilnonedre_common_web::{util::error::svc_err_internal_msg, ApiError};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use tonic::Status;
use utoipa::ToSchema;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    DeriveActiveEnum,
    EnumIter,
    ToSchema,
    Hash,
)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "workflow_biz_name")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowBizName {
    /// 订单
    #[sea_orm(string_value = "TRADE_ORDER")]
    TradeOrder,

    /// 采购订单
    #[sea_orm(string_value = "PROCUREMENT_PURCHASE_ORDER")]
    ProcurementPurchaseOrder,
}

impl FromStr for WorkflowBizName {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "TRADE_ORDER" => Ok(Self::TradeOrder),
            "PROCUREMENT_PURCHASE_ORDER" => Ok(Self::ProcurementPurchaseOrder),
            _ => Err(format!("非法 workflow_biz_name: {value}")),
        }
    }
}

impl From<WorkflowBizName> for GrpcWorkflowBizName {
    fn from(value: WorkflowBizName) -> Self {
        match value {
            WorkflowBizName::TradeOrder => Self::TradeOrder,
            WorkflowBizName::ProcurementPurchaseOrder => Self::ProcurementPurchaseOrder,
        }
    }
}

impl TryFrom<GrpcWorkflowBizName> for WorkflowBizName {
    type Error = String;

    fn try_from(value: GrpcWorkflowBizName) -> Result<Self, Self::Error> {
        match value {
            GrpcWorkflowBizName::TradeOrder => Ok(Self::TradeOrder),
            GrpcWorkflowBizName::ProcurementPurchaseOrder => Ok(Self::ProcurementPurchaseOrder),
            GrpcWorkflowBizName::Unspecified => Err("workflow_biz_name 未指定".to_string()),
        }
    }
}

impl From<WorkflowBizName> for i32 {
    fn from(value: WorkflowBizName) -> Self {
        GrpcWorkflowBizName::from(value) as i32
    }
}

impl TryFrom<i32> for WorkflowBizName {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let grpc_value = GrpcWorkflowBizName::try_from(value)
            .map_err(|_| format!("非法 workflow_biz_name: {value}"))?;

        grpc_value.try_into()
    }
}

pub fn svc_to_workflow_biz_name(value: &i32) -> Result<WorkflowBizName, ApiError> {
    WorkflowBizName::try_from(*value).map_err(|e| svc_err_internal_msg(&e))
}

pub fn grpc_to_workflow_biz_name(value: &i32) -> Result<WorkflowBizName, Status> {
    WorkflowBizName::try_from(*value).map_err(|e| grpc_err_internal_msg(&e))
}

pub fn svc_to_grpc_workflow_biz_name(value: &i32) -> Result<GrpcWorkflowBizName, ApiError> {
    GrpcWorkflowBizName::try_from(*value)
        .map_err(|_| svc_err_internal_msg(&format!("非法 workflow_biz_name: {value}")))
}

pub fn grpc_to_grpc_workflow_biz_name(value: &i32) -> Result<GrpcWorkflowBizName, Status> {
    GrpcWorkflowBizName::try_from(*value)
        .map_err(|_| grpc_err_internal_msg(&format!("非法 workflow_biz_name: {value}")))
}
