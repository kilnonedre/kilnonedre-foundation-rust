use once_cell::sync::Lazy;
use tokio::sync::Mutex;
use tonic::transport::Channel;
use tonic::{Request, Status};

use crate::workflow::grpc_workflow_instance_service_client::GrpcWorkflowInstanceServiceClient;
use crate::workflow::{
    GrpcWorkflowInstanceServiceBatchReadRequest, GrpcWorkflowInstanceServiceBatchReadResponse,
    GrpcWorkflowInstanceServiceReadRequest, GrpcWorkflowInstanceServiceReadResponse,
};

static GLOBAL_CLIENT: Lazy<Mutex<Option<GrpcWorkflowInstanceClient>>> =
    Lazy::new(|| Mutex::new(None));

#[derive(Debug)]
pub struct GrpcWorkflowInstanceClient {
    inner: GrpcWorkflowInstanceServiceClient<Channel>,
}

impl GrpcWorkflowInstanceClient {
    pub async fn init(addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        if lock.is_none() {
            let client = GrpcWorkflowInstanceServiceClient::connect(addr.to_string()).await?;
            *lock = Some(GrpcWorkflowInstanceClient { inner: client });
        }
        Ok(())
    }

    pub async fn read(
        payload: GrpcWorkflowInstanceServiceReadRequest,
    ) -> Result<GrpcWorkflowInstanceServiceReadResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.read(request).await?;
        Ok(response.into_inner())
    }

    pub async fn batch_read(
        payload: GrpcWorkflowInstanceServiceBatchReadRequest,
    ) -> Result<GrpcWorkflowInstanceServiceBatchReadResponse, Status> {
        let mut lock = GLOBAL_CLIENT.lock().await;
        let client = lock.as_mut().unwrap();
        let request = Request::new(payload);
        let response = client.inner.batch_read(request).await?;
        Ok(response.into_inner())
    }
}
