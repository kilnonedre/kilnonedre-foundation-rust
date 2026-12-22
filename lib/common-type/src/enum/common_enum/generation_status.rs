use std::str::FromStr;

use kilnonedre_common_grpc::{common::GrpcGenerationStatus, util::error::grpc_err_internal_msg};
use kilnonedre_common_web::{util::error::svc_err_internal_msg, ApiError};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use tonic::Status;
use utoipa::ToSchema;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, DeriveActiveEnum, EnumIter, ToSchema,
)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "generation_status")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GenerationStatus {
    /// 待生成
    #[sea_orm(string_value = "PENDING")]
    Pending,

    /// 已生成
    #[sea_orm(string_value = "GENERATED")]
    Generated,

    /// 待重新生成
    #[sea_orm(string_value = "OUTDATED")]
    Outdated,
}

impl FromStr for GenerationStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "PENDING" => Ok(Self::Pending),
            "GENERATED" => Ok(Self::Generated),
            "OUTDATED" => Ok(Self::Outdated),
            _ => Err(format!("非法 generation_status: {value}")),
        }
    }
}

impl From<GenerationStatus> for GrpcGenerationStatus {
    fn from(value: GenerationStatus) -> Self {
        match value {
            GenerationStatus::Pending => Self::Pending,
            GenerationStatus::Generated => Self::Generated,
            GenerationStatus::Outdated => Self::Outdated,
        }
    }
}

impl TryFrom<GrpcGenerationStatus> for GenerationStatus {
    type Error = String;

    fn try_from(value: GrpcGenerationStatus) -> Result<Self, Self::Error> {
        match value {
            GrpcGenerationStatus::Pending => Ok(Self::Pending),
            GrpcGenerationStatus::Generated => Ok(Self::Generated),
            GrpcGenerationStatus::Outdated => Ok(Self::Outdated),
            GrpcGenerationStatus::Unspecified => Err("generation_status 未指定".to_string()),
        }
    }
}

impl From<GenerationStatus> for i32 {
    fn from(value: GenerationStatus) -> Self {
        GrpcGenerationStatus::from(value) as i32
    }
}

impl TryFrom<i32> for GenerationStatus {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let grpc_value = GrpcGenerationStatus::try_from(value)
            .map_err(|_| format!("非法 generation_status: {value}"))?;

        grpc_value.try_into()
    }
}

pub fn svc_to_generation_status(value: &i32) -> Result<GenerationStatus, ApiError> {
    GenerationStatus::try_from(value.clone()).map_err(|e| svc_err_internal_msg(&e))
}

pub fn grpc_to_generation_status(value: &i32) -> Result<GenerationStatus, Status> {
    GenerationStatus::try_from(value.clone()).map_err(|e| grpc_err_internal_msg(&e))
}

pub fn svc_to_grpc_generation_status(value: &i32) -> Result<GrpcGenerationStatus, ApiError> {
    GrpcGenerationStatus::try_from(value.clone())
        .map_err(|_| svc_err_internal_msg(&format!("非法 generation_status: {value}")))
}

pub fn grpc_to_grpc_generation_status(value: &i32) -> Result<GrpcGenerationStatus, Status> {
    GrpcGenerationStatus::try_from(value.clone())
        .map_err(|_| grpc_err_internal_msg(&format!("非法 generation_status: {value}")))
}
