use std::collections::HashMap;

use kilnonedre_common_grpc::crm::GrpcCrmAccountResponse;
use kilnonedre_common_misc::util::string_to_uuid::{svc_parse_uuid, svc_parse_uuid_opt};
use kilnonedre_common_type::{
    lookup_required, to_common_snap, CrmAccountModel, CrmAccountSnap, CrmAggregateAccountModel,
    CrmAggregateMerchantModel, CrmCompositeAccountModel, CrmCompositeMerchantModel,
    CrmMerchantSnap,
};
use kilnonedre_common_web::ApiError;
use uuid::Uuid;

use crate::mapper::crm_mapper::account_role_mapper;

fn extract_base(
    grpc_model: &GrpcCrmAccountResponse,
) -> Result<(Uuid, Uuid, Uuid, Option<Uuid>), ApiError> {
    let id = svc_parse_uuid(&grpc_model.id)?;
    let merchant_id = svc_parse_uuid(&grpc_model.merchant_id)?;
    let profile_id = svc_parse_uuid(&grpc_model.profile_id)?;
    let avatar_id = svc_parse_uuid_opt(&grpc_model.avatar_id)?;

    Ok((id, merchant_id, profile_id, avatar_id))
}

pub fn grpc_to_model(grpc_model: &GrpcCrmAccountResponse) -> Result<CrmAccountModel, ApiError> {
    let (id, merchant_id, profile_id, avatar_id) = extract_base(grpc_model)?;

    let roles = account_role_mapper::batch_grpc_to_model(&grpc_model.roles)?;

    let result = CrmAccountModel {
        id,
        merchant_id,
        profile_id,
        username: grpc_model.username.clone(),
        handle: grpc_model.handle.clone(),
        email: grpc_model.email.clone(),
        phone: grpc_model.phone.clone(),
        avatar_id,
        roles,
    };

    Ok(result)
}

pub fn grpc_to_composite(
    grpc_model: &GrpcCrmAccountResponse,
    merchant_map: &HashMap<Uuid, CrmCompositeMerchantModel>,
) -> Result<CrmCompositeAccountModel, ApiError> {
    let (id, merchant_id, profile_id, avatar_id) = extract_base(grpc_model)?;

    let roles = account_role_mapper::batch_grpc_to_composite(&grpc_model.roles, merchant_map)?;

    let result = CrmCompositeAccountModel {
        id,
        merchant: lookup_required(&merchant_id, merchant_map),
        profile_id,
        username: grpc_model.username.clone(),
        handle: grpc_model.handle.clone(),
        email: grpc_model.email.clone(),
        phone: grpc_model.phone.clone(),
        avatar_id,
        roles,
    };

    Ok(result)
}

pub fn grpc_to_aggregate(
    grpc_model: &GrpcCrmAccountResponse,
    merchant_map: &HashMap<Uuid, CrmAggregateMerchantModel>,
) -> Result<CrmAggregateAccountModel, ApiError> {
    let (id, merchant_id, profile_id, avatar_id) = extract_base(&grpc_model)?;

    let roles = account_role_mapper::batch_grpc_to_aggregate(&grpc_model.roles, merchant_map)?;

    let result = CrmAggregateAccountModel {
        id,
        merchant: lookup_required(&merchant_id, merchant_map),
        profile_id,
        username: grpc_model.username.clone(),
        handle: grpc_model.handle.clone(),
        email: grpc_model.email.clone(),
        phone: grpc_model.phone.clone(),
        avatar_id,
        roles,
    };

    Ok(result)
}

pub fn grpc_to_snap(
    grpc_model: &GrpcCrmAccountResponse,
    merchant_snap_map: &HashMap<Uuid, CrmMerchantSnap>,
) -> Result<CrmAccountSnap, ApiError> {
    let (id, merchant_id, profile_id, avatar_id) = extract_base(&grpc_model)?;

    let roles = account_role_mapper::batch_grpc_to_snap(&grpc_model.roles, merchant_snap_map)?;

    let result = CrmAccountSnap {
        profile_id,
        username: grpc_model.username.clone(),
        handle: grpc_model.handle.clone(),
        email: grpc_model.email.clone(),
        phone: grpc_model.phone.clone(),
        avatar_id,
        roles,
        meta: to_common_snap::model_to_common_snap(&id, &merchant_id, merchant_snap_map),
    };

    Ok(result)
}
