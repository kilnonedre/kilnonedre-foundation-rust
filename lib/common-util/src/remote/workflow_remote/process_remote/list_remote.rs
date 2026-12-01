use kilnonedre_common_grpc::{
    workflow::{WorkflowProcessServiceListRequest, WorkflowProcessServiceListResponse},
    GrpcWorkflowProcessClient,
};
use kilnonedre_common_misc::util::operator_context::operator_context_to_grpc;
use kilnonedre_common_type::OperatorContext;

use kilnonedre_common_web::{util::error::svc_err_internal, ApiError};

pub async fn list(
    operator_context: &OperatorContext,
    biz_name: &String,
    page: &u64,
    size: &u64,
) -> Result<WorkflowProcessServiceListResponse, ApiError> {
    let grpc_operator_context = operator_context_to_grpc(operator_context);
    let resp = GrpcWorkflowProcessClient::list(WorkflowProcessServiceListRequest {
        operator_context: Some(grpc_operator_context),
        biz_name: biz_name.clone(),
        page: *page,
        size: *size,
    })
    .await
    .map_err(|e| svc_err_internal(e, "流程列表查询失败"))?;

    Ok(resp)
}
