use std::time::Duration;

use kilnonedre_common_web::{util::error::svc_err_internal, ApiError};
use rdkafka::{
    admin::{AdminClient, AdminOptions, NewTopic, TopicReplication},
    client::DefaultClientContext,
    error::RDKafkaErrorCode,
    ClientConfig,
};

/// Kafka 管理客户端
pub type KafkaAdminClient = AdminClient<DefaultClientContext>;

/// 创建 Kafka 管理客户端
pub fn build_admin_client(bootstrap_servers: &str) -> Result<KafkaAdminClient, ApiError> {
    ClientConfig::new()
        // Kafka Broker 地址
        .set("bootstrap.servers", bootstrap_servers)
        .create()
        .map_err(|e| svc_err_internal(e, "Kafka Admin Client 创建失败"))
}

/// 创建不存在的 Kafka Topic
pub async fn create_topics_if_not_exists(
    admin: &KafkaAdminClient,
    topics: &[&str],
) -> Result<(), ApiError> {
    let new_topics = topics
        .iter()
        .map(|topic| NewTopic::new(topic, 1, TopicReplication::Fixed(1)))
        .collect::<Vec<_>>();

    let result = admin
        .create_topics(
            &new_topics,
            &AdminOptions::new().operation_timeout(Some(Duration::from_secs(10))),
        )
        .await
        .map_err(|e| svc_err_internal(e, "Kafka Topic 创建请求失败"))?;

    for item in result {
        match item {
            Ok(topic) => {
                log::info!("Kafka Topic 创建成功: {}", topic);
            }

            Err((topic, RDKafkaErrorCode::TopicAlreadyExists)) => {
                log::info!("Kafka Topic 已存在: {}", topic);
            }

            Err((topic, err)) => {
                log::error!("Kafka Topic 创建失败: {}, error={:?}", topic, err);

                return Err(svc_err_internal(err, "Kafka Topic 创建失败"));
            }
        }
    }

    Ok(())
}

/// 初始化 Kafka Topic
pub async fn init_kafka_topics(bootstrap_servers: &str, topics: &[&str]) -> Result<(), ApiError> {
    let admin = build_admin_client(bootstrap_servers)?;

    create_topics_if_not_exists(&admin, topics).await?;

    Ok(())
}
