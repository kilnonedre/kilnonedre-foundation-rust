use kilnonedre_common_grpc::{
    workflow::WorkflowProcessServiceStartRequest, GrpcWorkflowProcessClient,
};
use kilnonedre_common_misc::util::operator_context::operator_context_to_grpc;
use kilnonedre_common_type::OperatorContext;
use uuid::Uuid;

use kilnonedre_common_web::{util::error::svc_err_internal, ApiError};

pub async fn start(
    operator_context: &OperatorContext,
    biz_name: &String,
    biz_id: &Uuid,
) -> Result<(), ApiError> {
    let grpc_operator_context = operator_context_to_grpc(operator_context);
    GrpcWorkflowProcessClient::start(WorkflowProcessServiceStartRequest {
        operator_context: Some(grpc_operator_context),
        biz_name: biz_name.clone(),
        biz_id: biz_id.to_string(),
    })
    .await
    .map_err(|e| svc_err_internal(e, "流程启动失败"))?;

    Ok(())
}
