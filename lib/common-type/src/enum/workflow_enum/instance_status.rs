use std::str::FromStr;

use kilnonedre_common_grpc::{
    util::error::grpc_err_internal_msg, workflow::WorkflowProcessServiceInstanceStatus,
};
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
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "instance_status")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InstanceStatus {
    /// 运行中
    #[sea_orm(string_value = "RUNNING")]
    Running,

    /// 已完成
    #[sea_orm(string_value = "COMPLETED")]
    Completed,

    /// 驳回
    #[sea_orm(string_value = "REJECTED")]
    Rejected,

    /// 撤销
    #[sea_orm(string_value = "CANCELLED")]
    Cancelled,
}

impl FromStr for InstanceStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "RUNNING" => Ok(Self::Running),
            "COMPLETED" => Ok(Self::Completed),
            "REJECTED" => Ok(Self::Rejected),
            "CANCELLED" => Ok(Self::Cancelled),
            _ => Err(format!("非法 instance_status: {value}")),
        }
    }
}

impl From<InstanceStatus> for WorkflowProcessServiceInstanceStatus {
    fn from(value: InstanceStatus) -> Self {
        match value {
            InstanceStatus::Running => Self::Running,
            InstanceStatus::Completed => Self::Completed,
            InstanceStatus::Rejected => Self::Rejected,
            InstanceStatus::Cancelled => Self::Cancelled,
        }
    }
}

impl TryFrom<WorkflowProcessServiceInstanceStatus> for InstanceStatus {
    type Error = String;

    fn try_from(value: WorkflowProcessServiceInstanceStatus) -> Result<Self, Self::Error> {
        match value {
            WorkflowProcessServiceInstanceStatus::Running => Ok(Self::Running),
            WorkflowProcessServiceInstanceStatus::Completed => Ok(Self::Completed),
            WorkflowProcessServiceInstanceStatus::Rejected => Ok(Self::Rejected),
            WorkflowProcessServiceInstanceStatus::Cancelled => Ok(Self::Cancelled),
            WorkflowProcessServiceInstanceStatus::Unspecified => {
                Err("instance_status 未指定".to_string())
            }
        }
    }
}

impl From<InstanceStatus> for i32 {
    fn from(value: InstanceStatus) -> Self {
        WorkflowProcessServiceInstanceStatus::from(value) as i32
    }
}

impl TryFrom<i32> for InstanceStatus {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let grpc_value = WorkflowProcessServiceInstanceStatus::try_from(value)
            .map_err(|_| format!("非法 instance_status: {value}"))?;

        grpc_value.try_into()
    }
}

pub fn svc_to_instance_status(value: i32) -> Result<InstanceStatus, ApiError> {
    InstanceStatus::try_from(value).map_err(|e| svc_err_internal_msg(&e))
}

pub fn grpc_to_instance_status(value: i32) -> Result<InstanceStatus, Status> {
    InstanceStatus::try_from(value).map_err(|e| grpc_err_internal_msg(&e))
}

pub fn svc_to_grpc_instance_status(
    value: i32,
) -> Result<WorkflowProcessServiceInstanceStatus, ApiError> {
    WorkflowProcessServiceInstanceStatus::try_from(value)
        .map_err(|_| svc_err_internal_msg(&format!("非法 instance_status: {}", value)))
}

pub fn grpc_to_grpc_instance_status(
    value: i32,
) -> Result<WorkflowProcessServiceInstanceStatus, Status> {
    WorkflowProcessServiceInstanceStatus::try_from(value)
        .map_err(|_| grpc_err_internal_msg(&format!("非法 instance_status: {}", value)))
}
