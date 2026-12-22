use kilnonedre_common_grpc::{
    crm::{
        GrpcCrmAccountResponse, GrpcCrmAccountServiceOperatorIdentity,
        GrpcCrmAccountServiceReadRequest,
    },
    GrpcCrmAccountClient,
};
use kilnonedre_common_type::{
    CrmAccountModel, CrmAccountSnap, CrmAggregateAccountModel, CrmCompositeAccountModel,
};

use kilnonedre_common_web::{
    util::error::{svc_err_internal, svc_err_internal_msg},
    ApiError,
};

use crate::{
    account_remote::util::load_dependencies, mapper::crm_mapper::account_mapper, merchant_remote,
};

async fn read(
    payload: &GrpcCrmAccountServiceOperatorIdentity,
) -> Result<GrpcCrmAccountResponse, ApiError> {
    let resp = GrpcCrmAccountClient::read(GrpcCrmAccountServiceReadRequest {
        item: Some(payload.clone()),
    })
    .await
    .map_err(|e| svc_err_internal(e, "用户获取失败"))?;

    let account = resp
        .account
        .ok_or_else(|| svc_err_internal_msg("用户不存在"))?;

    Ok(account)
}

pub async fn read_model(
    payload: &GrpcCrmAccountServiceOperatorIdentity,
) -> Result<CrmAccountModel, ApiError> {
    let account = read(payload).await?;
    let account_model = account_mapper::grpc_to_model(&account)?;
    Ok(account_model)
}

pub async fn read_composite(
    payload: &GrpcCrmAccountServiceOperatorIdentity,
) -> Result<CrmCompositeAccountModel, ApiError> {
    let account = read(payload).await?;

    let merchant_id_set = load_dependencies(&vec![account.clone()])?;
    let merchant_map = merchant_remote::list_composite_as_map(&merchant_id_set).await?;

    let account_composite = account_mapper::grpc_to_composite(&account, &merchant_map)?;

    Ok(account_composite)
}

pub async fn read_aggregate(
    payload: &GrpcCrmAccountServiceOperatorIdentity,
) -> Result<CrmAggregateAccountModel, ApiError> {
    let account = read(payload).await?;

    let merchant_id_set = load_dependencies(&vec![account.clone()])?;
    let merchant_map = merchant_remote::list_aggregate_as_map(&merchant_id_set).await?;

    let account_aggregate = account_mapper::grpc_to_aggregate(&account, &merchant_map)?;

    Ok(account_aggregate)
}

pub async fn read_snap(
    payload: &GrpcCrmAccountServiceOperatorIdentity,
) -> Result<CrmAccountSnap, ApiError> {
    let account = read(payload).await?;

    let merchant_id_set = load_dependencies(&vec![account.clone()])?;
    let merchant_snap_map = merchant_remote::list_snap_as_map(&merchant_id_set).await?;

    let account_snap = account_mapper::grpc_to_snap(&account, &merchant_snap_map)?;

    Ok(account_snap)
}
