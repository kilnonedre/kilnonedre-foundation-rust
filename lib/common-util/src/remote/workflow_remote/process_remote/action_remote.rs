use kilnonedre_common_grpc::{
    workflow::WorkflowProcessServiceActionRequest, GrpcWorkflowProcessClient,
};
use kilnonedre_common_misc::util::operator_context::operator_context_to_grpc;
use kilnonedre_common_type::{OperatorContext, TaskAction};
use uuid::Uuid;

use kilnonedre_common_web::{util::error::svc_err_internal, ApiError};

pub async fn action(
    operator_context: &OperatorContext,
    biz_name: &String,
    biz_id: &Uuid,
    action: &TaskAction,
    comment: &String,
) -> Result<(), ApiError> {
    let grpc_operator_context = operator_context_to_grpc(operator_context);
    GrpcWorkflowProcessClient::action(WorkflowProcessServiceActionRequest {
        operator_context: Some(grpc_operator_context),
        biz_name: biz_name.clone(),
        biz_id: biz_id.to_string(),
        action: (*action).into(),
        comment: comment.clone(),
    })
    .await
    .map_err(|e| svc_err_internal(e, "流程审批失败"))?;

    Ok(())
}
