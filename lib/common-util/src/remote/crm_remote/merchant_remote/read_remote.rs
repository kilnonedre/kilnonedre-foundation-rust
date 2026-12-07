use kilnonedre_common_grpc::{
    crm::{GrpcCrmMerchantServiceMerchantResponse, GrpcCrmMerchantServiceReadRequest},
    GrpcCrmMerchantClient,
};
use kilnonedre_common_type::{
    CrmAggregateMerchantModel, CrmCompositeMerchantModel, CrmMerchantModel, CrmMerchantSnap,
};
use uuid::Uuid;

use kilnonedre_common_web::{
    util::error::{svc_err_internal, svc_err_internal_msg},
    ApiError,
};

use crate::mapper::crm_mapper::merchant_mapper;

async fn read(id: &Uuid) -> Result<GrpcCrmMerchantServiceMerchantResponse, ApiError> {
    let id_str = id.to_string();

    let resp = GrpcCrmMerchantClient::read(GrpcCrmMerchantServiceReadRequest { id: id_str })
        .await
        .map_err(|e| svc_err_internal(e, "租户获取失败"))?;

    let merchant = resp
        .merchant
        .ok_or_else(|| svc_err_internal_msg("未获取租户"))?;

    Ok(merchant)
}

pub async fn read_snap(id: &Uuid) -> Result<CrmMerchantSnap, ApiError> {
    let grpc_merchant = read(id).await?;
    let merchant = merchant_mapper::grpc_to_snap(grpc_merchant)?;
    Ok(merchant)
}

pub async fn read_aggregate(id: &Uuid) -> Result<CrmAggregateMerchantModel, ApiError> {
    let grpc_merchant = read(id).await?;
    let merchant = merchant_mapper::grpc_to_aggregate(grpc_merchant)?;
    Ok(merchant)
}

pub async fn read_composite(id: &Uuid) -> Result<CrmCompositeMerchantModel, ApiError> {
    let grpc_merchant = read(id).await?;
    let merchant = merchant_mapper::grpc_to_composite(grpc_merchant)?;
    Ok(merchant)
}

pub async fn read_model(id: &Uuid) -> Result<CrmMerchantModel, ApiError> {
    let grpc_merchant = read(id).await?;
    let merchant = merchant_mapper::grpc_to_model(grpc_merchant)?;
    Ok(merchant)
}
