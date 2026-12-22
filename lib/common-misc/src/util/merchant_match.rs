use std::collections::HashSet;

use kilnonedre_common_config::env::SYS_ID;
use kilnonedre_common_type::{OperatorContext, OperatorType};
use kilnonedre_common_web::{util::error::svc_err_internal_msg, ApiError};
use uuid::Uuid;

pub fn ensure_merchant_match(
    operator_context: &OperatorContext,
    target_merchant_id: &Uuid,
) -> Result<(), ApiError> {
    if operator_context.merchant_id == *target_merchant_id {
        return Ok(());
    }
    if operator_context.operator_type == OperatorType::Admin
        && operator_context.user_id == *SYS_ID
        && operator_context.merchant_id == *SYS_ID
    {
        return Ok(());
    }

    Err(svc_err_internal_msg("无权操作该数据"))
}

pub fn batch_ensure_merchant_match(
    operator_context: &OperatorContext,
    merchant_id_set: &HashSet<Uuid>,
) -> Result<(), ApiError> {
    for merchant_id in merchant_id_set {
        ensure_merchant_match(operator_context, merchant_id)?;
    }

    Ok(())
}

pub fn is_super_admin(operator_context: &OperatorContext) -> bool {
    operator_context.operator_type == OperatorType::Admin && operator_context.merchant_id == *SYS_ID
}

pub fn resolve_merchant_id(operator_context: &OperatorContext, merchant_id: &Option<Uuid>) -> Uuid {
    merchant_id.unwrap_or(operator_context.merchant_id)
}
