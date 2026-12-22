use std::collections::HashMap;

use kilnonedre_common_grpc::crm::GrpcCrmAccountRoleResponse;
use kilnonedre_common_misc::util::{collect_map::try_collect_map, string_to_uuid::svc_parse_uuid};
use kilnonedre_common_type::{
    lookup_required, to_common_snap, CrmAccountRoleModel, CrmAccountRoleSnap,
    CrmAggregateAccountRoleModel, CrmAggregateMerchantModel, CrmCompositeAccountRoleModel,
    CrmCompositeMerchantModel, CrmMerchantSnap,
};
use kilnonedre_common_web::ApiError;
use uuid::Uuid;

fn extract_base(grpc_model: &GrpcCrmAccountRoleResponse) -> Result<(Uuid, Uuid), ApiError> {
    let id = svc_parse_uuid(&grpc_model.id)?;
    let merchant_id = svc_parse_uuid(&grpc_model.merchant_id)?;

    Ok((id, merchant_id))
}

pub fn grpc_to_model(
    grpc_model: &GrpcCrmAccountRoleResponse,
) -> Result<CrmAccountRoleModel, ApiError> {
    let (id, merchant_id) = extract_base(grpc_model)?;

    let result = CrmAccountRoleModel {
        id,
        merchant_id,
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
    };

    Ok(result)
}

pub fn batch_grpc_to_model(
    grpc_models: &Vec<GrpcCrmAccountRoleResponse>,
) -> Result<Vec<CrmAccountRoleModel>, ApiError> {
    try_collect_map(&grpc_models, |grpc_model| grpc_to_model(&grpc_model))
}

pub fn grpc_to_composite(
    grpc_model: &GrpcCrmAccountRoleResponse,
    merchant_map: &HashMap<Uuid, CrmCompositeMerchantModel>,
) -> Result<CrmCompositeAccountRoleModel, ApiError> {
    let (id, merchant_id) = extract_base(grpc_model)?;

    let result = CrmCompositeAccountRoleModel {
        id,
        merchant: lookup_required(&merchant_id, merchant_map),
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
    };

    Ok(result)
}

pub fn batch_grpc_to_composite(
    grpc_models: &Vec<GrpcCrmAccountRoleResponse>,
    merchant_map: &HashMap<Uuid, CrmCompositeMerchantModel>,
) -> Result<Vec<CrmCompositeAccountRoleModel>, ApiError> {
    try_collect_map(&grpc_models, |grpc_model| {
        grpc_to_composite(&grpc_model, merchant_map)
    })
}

pub fn grpc_to_aggregate(
    grpc_model: &GrpcCrmAccountRoleResponse,
    merchant_map: &HashMap<Uuid, CrmAggregateMerchantModel>,
) -> Result<CrmAggregateAccountRoleModel, ApiError> {
    let (id, merchant_id) = extract_base(&grpc_model)?;

    let result = CrmAggregateAccountRoleModel {
        id,
        merchant: lookup_required(&merchant_id, merchant_map),
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
    };

    Ok(result)
}

pub fn batch_grpc_to_aggregate(
    grpc_models: &Vec<GrpcCrmAccountRoleResponse>,
    merchant_map: &HashMap<Uuid, CrmAggregateMerchantModel>,
) -> Result<Vec<CrmAggregateAccountRoleModel>, ApiError> {
    try_collect_map(&grpc_models, |grpc_model| {
        grpc_to_aggregate(&grpc_model, merchant_map)
    })
}

pub fn grpc_to_snap(
    grpc_model: &GrpcCrmAccountRoleResponse,
    merchant_snap_map: &HashMap<Uuid, CrmMerchantSnap>,
) -> Result<CrmAccountRoleSnap, ApiError> {
    let (id, merchant_id) = extract_base(&grpc_model)?;

    let result = CrmAccountRoleSnap {
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
        meta: to_common_snap::model_to_common_snap(&id, &merchant_id, merchant_snap_map),
    };

    Ok(result)
}

pub fn batch_grpc_to_snap(
    grpc_models: &Vec<GrpcCrmAccountRoleResponse>,
    merchant_snap_map: &HashMap<Uuid, CrmMerchantSnap>,
) -> Result<Vec<CrmAccountRoleSnap>, ApiError> {
    try_collect_map(&grpc_models, |grpc_model| {
        grpc_to_snap(&grpc_model, merchant_snap_map)
    })
}
