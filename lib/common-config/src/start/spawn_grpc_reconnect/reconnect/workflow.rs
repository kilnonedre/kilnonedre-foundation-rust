use kilnonedre_common_grpc::{GrpcWorkflowInstanceClient, GrpcWorkflowProcessClient};

use crate::{
    env::{grpc_host::GRPC_WORKFLOW_HOST, grpc_port::GRPC_WORKFLOW_PORT},
    start::spawn_grpc_reconnect::spawn_grpc_reconnect,
};

pub fn spawn_workflow_process_grpc_reconnect() {
    spawn_grpc_reconnect(
        "WorkflowProcess",
        format!("{}:{}", *GRPC_WORKFLOW_HOST, *GRPC_WORKFLOW_PORT),
        |addr| async move {
            GrpcWorkflowProcessClient::init(&addr)
                .await
                .map_err(|e| e.into())
        },
    );
}

pub fn spawn_workflow_instance_grpc_reconnect() {
    spawn_grpc_reconnect(
        "WorkflowInstance",
        format!("{}:{}", *GRPC_WORKFLOW_HOST, *GRPC_WORKFLOW_PORT),
        |addr| async move {
            GrpcWorkflowInstanceClient::init(&addr)
                .await
                .map_err(|e| e.into())
        },
    );
}
