use kilnonedre_common_grpc::{common::GrpcOperationMeta, crm::GrpcCrmMerchantResponse};
use kilnonedre_common_misc::util::{
    map::map_opt,
    string_to_uuid::{svc_parse_uuid, svc_parse_uuid_opt},
};
use kilnonedre_common_type::{
    CrmAggregateMerchantModel, CrmCompositeMerchantModel, CrmMerchantModel, CrmMerchantSnap,
};
use kilnonedre_common_web::{util::error::svc_err_internal_msg, ApiError};
use uuid::Uuid;

use crate::mapper::common_mapper::operation_meta_mapper;

fn extract_base(
    grpc_model: &GrpcCrmMerchantResponse,
) -> Result<
    (
        Uuid,
        Option<Uuid>,
        GrpcOperationMeta,
        Option<GrpcOperationMeta>,
    ),
    ApiError,
> {
    let id = svc_parse_uuid(&grpc_model.id)?;
    let logo_id = svc_parse_uuid_opt(&grpc_model.logo_id)?;
    let grpc_created_by = grpc_model
        .created_by
        .clone()
        .ok_or_else(|| svc_err_internal_msg("创建人不存在"))?;
    let grpc_updated_by = grpc_model.updated_by.clone();

    Ok((id, logo_id, grpc_created_by, grpc_updated_by))
}

pub fn grpc_to_model(grpc_model: &GrpcCrmMerchantResponse) -> Result<CrmMerchantModel, ApiError> {
    let (id, logo_id, grpc_created_by, grpc_updated_by) = extract_base(grpc_model)?;

    let created_by = operation_meta_mapper::grpc_to_model(&grpc_created_by)?;
    let updated_by = map_opt(&grpc_updated_by, |updated_by| {
        operation_meta_mapper::grpc_to_model(updated_by)
    })
    .transpose()?;

    let result = CrmMerchantModel {
        id,
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
        license_no: grpc_model.license_no.clone(),
        logo_id,
        created_by,
        updated_by,
    };

    Ok(result)
}

pub fn grpc_to_composite(
    grpc_model: &GrpcCrmMerchantResponse,
) -> Result<CrmCompositeMerchantModel, ApiError> {
    let (id, logo_id, grpc_created_by, grpc_updated_by) = extract_base(grpc_model)?;

    let created_by = operation_meta_mapper::grpc_to_composite(&grpc_created_by)?;
    let updated_by =
        map_opt(&grpc_updated_by, operation_meta_mapper::grpc_to_composite).transpose()?;

    let result = CrmCompositeMerchantModel {
        id,
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
        license_no: grpc_model.license_no.clone(),
        logo_id,
        created_by,
        updated_by,
    };

    Ok(result)
}

pub fn grpc_to_aggregate(
    grpc_model: &GrpcCrmMerchantResponse,
) -> Result<CrmAggregateMerchantModel, ApiError> {
    let (id, logo_id, grpc_created_by, grpc_updated_by) = extract_base(grpc_model)?;

    let created_by = operation_meta_mapper::grpc_to_aggregate(&grpc_created_by)?;
    let updated_by =
        map_opt(&grpc_updated_by, operation_meta_mapper::grpc_to_aggregate).transpose()?;

    let result = CrmAggregateMerchantModel {
        id,
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
        license_no: grpc_model.license_no.clone(),
        logo_id,
        created_by,
        updated_by,
    };

    Ok(result)
}

pub fn grpc_to_snap(grpc_model: &GrpcCrmMerchantResponse) -> Result<CrmMerchantSnap, ApiError> {
    let (id, logo_id, _, _) = extract_base(grpc_model)?;

    let result = CrmMerchantSnap {
        id,
        name: grpc_model.name.clone(),
        code: grpc_model.code.clone(),
        license_no: grpc_model.license_no.clone(),
        logo_id,
    };

    Ok(result)
}
