use once_cell::sync::Lazy;
use tokio::sync::Mutex;
use tonic::transport::Channel;
use tonic::{Request, Status};

use crate::workflow::workflow_process_service_client::WorkflowProcessServiceClient;
use crate::workflow::{
    WorkflowProcessServiceActionRequest, WorkflowProcessServiceActionResponse,
    WorkflowProcessServiceBatchReadByBizNameRequest,
    WorkflowProcessServiceBatchReadByBizNameResponse, WorkflowProcessServiceBatchReadRequest,
    WorkflowProcessServiceBatchReadResponse, WorkflowProcessServiceStartRequest,
    WorkflowProcessServiceStartResponse,
};

static GLOBAL_CLIENT: Lazy<Mutex<Option<GrpcWorkflowProcessClient>>> =
    Lazy::new(|| Mutex::new(None));

#[derive(Debug)]
pub struct GrpcWorkflowProcessClient {
    inner: WorkflowProcessServiceClient<Channel>,
}

impl GrpcWorkflowProcessClient {
    pub async fn init(addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        if lock.is_none() {
            let client = WorkflowProcessServiceClient::connect(addr.to_string()).await?;
            *lock = Some(GrpcWorkflowProcessClient { inner: client });
        }
        Ok(())
    }

    pub async fn start(
        payload: WorkflowProcessServiceStartRequest,
    ) -> Result<WorkflowProcessServiceStartResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.start(request).await?;
        Ok(response.into_inner())
    }

    pub async fn action(
        payload: WorkflowProcessServiceActionRequest,
    ) -> Result<WorkflowProcessServiceActionResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.action(request).await?;
        Ok(response.into_inner())
    }

    pub async fn batch_read(
        payload: WorkflowProcessServiceBatchReadRequest,
    ) -> Result<WorkflowProcessServiceBatchReadResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.batch_read(request).await?;
        Ok(response.into_inner())
    }

    pub async fn batch_read_by_biz_name(
        payload: WorkflowProcessServiceBatchReadByBizNameRequest,
    ) -> Result<WorkflowProcessServiceBatchReadByBizNameResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.batch_read_by_biz_name(request).await?;
        Ok(response.into_inner())
    }
}
