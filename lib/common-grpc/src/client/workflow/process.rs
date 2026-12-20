use once_cell::sync::Lazy;
use tokio::sync::Mutex;
use tonic::transport::Channel;
use tonic::{Request, Status};

use crate::workflow::grpc_workflow_process_service_client::GrpcWorkflowProcessServiceClient;
use crate::workflow::{
    GrpcWorkflowProcessServiceBatchReadByBizNameRequest,
    GrpcWorkflowProcessServiceBatchReadByBizNameResponse,
    GrpcWorkflowProcessServiceBatchReadRequest, GrpcWorkflowProcessServiceBatchReadResponse,
    GrpcWorkflowProcessServiceBatchStartRequest, GrpcWorkflowProcessServiceBatchStartResponse,
    GrpcWorkflowProcessServiceStartRequest, GrpcWorkflowProcessServiceStartResponse,
};

static GLOBAL_CLIENT: Lazy<Mutex<Option<GrpcWorkflowProcessClient>>> =
    Lazy::new(|| Mutex::new(None));

#[derive(Debug)]
pub struct GrpcWorkflowProcessClient {
    inner: GrpcWorkflowProcessServiceClient<Channel>,
}

impl GrpcWorkflowProcessClient {
    pub async fn init(addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        if lock.is_none() {
            let client = GrpcWorkflowProcessServiceClient::connect(addr.to_string()).await?;
            *lock = Some(GrpcWorkflowProcessClient { inner: client });
        }
        Ok(())
    }

    pub async fn start(
        payload: GrpcWorkflowProcessServiceStartRequest,
    ) -> Result<GrpcWorkflowProcessServiceStartResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.start(request).await?;
        Ok(response.into_inner())
    }

    pub async fn batch_start(
        payload: GrpcWorkflowProcessServiceBatchStartRequest,
    ) -> Result<GrpcWorkflowProcessServiceBatchStartResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.batch_start(request).await?;
        Ok(response.into_inner())
    }

    pub async fn batch_read(
        payload: GrpcWorkflowProcessServiceBatchReadRequest,
    ) -> Result<GrpcWorkflowProcessServiceBatchReadResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.batch_read(request).await?;
        Ok(response.into_inner())
    }

    pub async fn batch_read_by_biz_name(
        payload: GrpcWorkflowProcessServiceBatchReadByBizNameRequest,
    ) -> Result<GrpcWorkflowProcessServiceBatchReadByBizNameResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.batch_read_by_biz_name(request).await?;
        Ok(response.into_inner())
    }
}
