use kilnonedre_common_grpc::common::GrpcOperationMeta;
use kilnonedre_common_misc::util::{
    string_to_datetime::svc_parse_datetime, string_to_uuid::svc_parse_uuid,
};
use kilnonedre_common_type::{
    svc_to_operator_type, AggregateOperationMetaModel, CompositeOperationMetaModel,
    OperationMetaModel, OperatorType,
};
use kilnonedre_common_web::ApiError;
use sea_orm::entity::prelude::DateTimeWithTimeZone;
use uuid::Uuid;

fn extract_base(
    grpc_model: &GrpcOperationMeta,
) -> Result<(Uuid, OperatorType, DateTimeWithTimeZone), ApiError> {
    let operator_id = svc_parse_uuid(&grpc_model.operator_id)?;
    let operator_type = svc_to_operator_type(grpc_model.operator_type)?;
    let operated_at = svc_parse_datetime(&grpc_model.operated_at)?;

    Ok((operator_id, operator_type, operated_at))
}

pub fn grpc_to_model(grpc_model: GrpcOperationMeta) -> Result<OperationMetaModel, ApiError> {
    let (operator_id, operator_type, operated_at) = extract_base(&grpc_model)?;

    let result = OperationMetaModel {
        operator_id,
        operator_type,
        operated_at,
    };

    Ok(result)
}

pub fn grpc_to_composite(
    grpc_model: GrpcOperationMeta,
) -> Result<CompositeOperationMetaModel, ApiError> {
    let (operator_id, operator_type, operated_at) = extract_base(&grpc_model)?;

    let result = CompositeOperationMetaModel {
        operator_id,
        operator_type,
        operated_at,
    };

    Ok(result)
}

pub fn grpc_to_aggregate(
    grpc_model: GrpcOperationMeta,
) -> Result<AggregateOperationMetaModel, ApiError> {
    let (operator_id, operator_type, operated_at) = extract_base(&grpc_model)?;

    let result = AggregateOperationMetaModel {
        operator_id,
        operator_type,
        operated_at,
    };

    Ok(result)
}
