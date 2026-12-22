use kilnonedre_common_grpc::common::GrpcOperationMeta;
use kilnonedre_common_misc::util::{
    string_to_datetime::{format_datetime, svc_parse_datetime},
    string_to_uuid::svc_parse_uuid,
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
    let operator_type = svc_to_operator_type(&grpc_model.operator_type)?;
    let operated_at = svc_parse_datetime(&grpc_model.operated_at)?;

    Ok((operator_id, operator_type, operated_at))
}

pub fn grpc_to_model(grpc_model: &GrpcOperationMeta) -> Result<OperationMetaModel, ApiError> {
    let (operator_id, operator_type, operated_at) = extract_base(grpc_model)?;

    let result = OperationMetaModel {
        operator_id,
        operator_type,
        operated_at,
    };

    Ok(result)
}

pub fn grpc_to_composite(
    grpc_model: &GrpcOperationMeta,
) -> Result<CompositeOperationMetaModel, ApiError> {
    let (operator_id, operator_type, operated_at) = extract_base(grpc_model)?;

    let result = CompositeOperationMetaModel {
        operator_id,
        operator_type,
        operated_at,
    };

    Ok(result)
}

pub fn grpc_to_aggregate(
    grpc_model: &GrpcOperationMeta,
) -> Result<AggregateOperationMetaModel, ApiError> {
    let (operator_id, operator_type, operated_at) = extract_base(grpc_model)?;

    let result = AggregateOperationMetaModel {
        operator_id,
        operator_type,
        operated_at,
    };

    Ok(result)
}

pub fn to_grpc(
    created_by: Uuid,
    created_by_type: OperatorType,
    created_at: DateTimeWithTimeZone,
    updated_by: Option<Uuid>,
    updated_by_type: Option<OperatorType>,
    updated_at: Option<DateTimeWithTimeZone>,
) -> (GrpcOperationMeta, Option<GrpcOperationMeta>) {
    let creator = GrpcOperationMeta {
        operator_id: created_by.to_string(),
        operator_type: created_by_type.into(),
        operated_at: format_datetime(&created_at),
    };

    let updater = match (updated_by, updated_by_type, updated_at) {
        (Some(operator_id), Some(operator_type), Some(operated_at)) => Some(GrpcOperationMeta {
            operator_id: operator_id.to_string(),
            operator_type: operator_type.into(),
            operated_at: format_datetime(&operated_at),
        }),
        _ => None,
    };

    (creator, updater)
}
