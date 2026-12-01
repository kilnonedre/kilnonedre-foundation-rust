use std::str::FromStr;

use kilnonedre_common_grpc::{
    util::error::grpc_err_internal_msg, workflow::WorkflowProcessServiceTaskAction,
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
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "task_action")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskAction {
    /// 通过
    #[sea_orm(string_value = "APPROVE")]
    Approve,

    /// 驳回
    #[sea_orm(string_value = "REJECT")]
    Reject,

    /// 撤销
    #[sea_orm(string_value = "CANCEL")]
    Cancel,

    /// 发起
    #[sea_orm(string_value = "AUTO_START")]
    AutoStart,

    /// 结束
    #[sea_orm(string_value = "AUTO_END")]
    AutoEnd,
}

impl FromStr for TaskAction {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "APPROVE" => Ok(Self::Approve),
            "REJECT" => Ok(Self::Reject),
            "CANCEL" => Ok(Self::Cancel),
            "AUTO_START" => Ok(Self::AutoStart),
            "AUTO_END" => Ok(Self::AutoEnd),
            _ => Err(format!("非法 task_action: {value}")),
        }
    }
}

impl From<TaskAction> for WorkflowProcessServiceTaskAction {
    fn from(value: TaskAction) -> Self {
        match value {
            TaskAction::Approve => Self::Approve,
            TaskAction::Reject => Self::Reject,
            TaskAction::Cancel => Self::Cancel,
            TaskAction::AutoStart => Self::AutoStart,
            TaskAction::AutoEnd => Self::AutoEnd,
        }
    }
}

impl TryFrom<WorkflowProcessServiceTaskAction> for TaskAction {
    type Error = String;

    fn try_from(value: WorkflowProcessServiceTaskAction) -> Result<Self, Self::Error> {
        match value {
            WorkflowProcessServiceTaskAction::Approve => Ok(Self::Approve),
            WorkflowProcessServiceTaskAction::Reject => Ok(Self::Reject),
            WorkflowProcessServiceTaskAction::Cancel => Ok(Self::Cancel),
            WorkflowProcessServiceTaskAction::AutoStart => Ok(Self::AutoStart),
            WorkflowProcessServiceTaskAction::AutoEnd => Ok(Self::AutoEnd),
            WorkflowProcessServiceTaskAction::Unspecified => Err("task_action 未指定".to_string()),
        }
    }
}

impl From<TaskAction> for i32 {
    fn from(value: TaskAction) -> Self {
        WorkflowProcessServiceTaskAction::from(value) as i32
    }
}

impl TryFrom<i32> for TaskAction {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let grpc_value = WorkflowProcessServiceTaskAction::try_from(value)
            .map_err(|_| format!("非法 task_action: {value}"))?;

        grpc_value.try_into()
    }
}

pub fn svc_to_task_action(value: i32) -> Result<TaskAction, ApiError> {
    TaskAction::try_from(value).map_err(|e| svc_err_internal_msg(&e))
}

pub fn grpc_to_task_action(value: i32) -> Result<TaskAction, Status> {
    TaskAction::try_from(value).map_err(|e| grpc_err_internal_msg(&e))
}

pub fn svc_to_grpc_task_action(value: i32) -> Result<WorkflowProcessServiceTaskAction, ApiError> {
    WorkflowProcessServiceTaskAction::try_from(value)
        .map_err(|_| svc_err_internal_msg(&format!("非法 task_action: {}", value)))
}

pub fn grpc_to_grpc_task_action(value: i32) -> Result<WorkflowProcessServiceTaskAction, Status> {
    WorkflowProcessServiceTaskAction::try_from(value)
        .map_err(|_| grpc_err_internal_msg(&format!("非法 task_action: {}", value)))
}
