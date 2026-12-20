use std::{collections::HashMap, time::Duration};

use futures::future::try_join_all;
use kilnonedre_common_grpc::util::error::grpc_err_internal;
use kilnonedre_common_web::{util::error::svc_err_internal, ApiError};
use rdkafka::{
    producer::{FutureProducer, FutureRecord},
    ClientConfig,
};
use serde::Serialize;
use tonic::Status;
use uuid::Uuid;

/// Kafka 生产者
pub type KafkaProducer = FutureProducer;

/// 创建 Kafka 生产者
pub fn build_producer(bootstrap_servers: &str) -> Result<KafkaProducer, ApiError> {
    ClientConfig::new()
        // Kafka Broker 地址
        .set("bootstrap.servers", bootstrap_servers)
        // 等待所有同步副本确认消息
        .set("acks", "all")
        // 开启幂等生产，避免内部重试导致消息重复
        .set("enable.idempotence", "true")
        // 消息投递总超时时间（包含内部重试）
        .set("message.timeout.ms", "60000")
        // 消息发送失败后的初始重试间隔
        .set("retry.backoff.ms", "1000")
        // 消息发送失败后的最大重试间隔
        .set("retry.backoff.max.ms", "5000")
        // 单连接允许同时存在的未确认请求数量
        .set("max.in.flight.requests.per.connection", "5")
        .create()
        .map_err(|e| svc_err_internal(e, "Kafka Producer 创建失败"))
}

/// 发送 JSON 消息
pub async fn send_json<T>(
    producer: &KafkaProducer,
    topic: &str,
    id: &Uuid,
    payload: &Option<T>,
) -> Result<(), ApiError>
where
    T: Serialize,
{
    let body = payload
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| svc_err_internal(e, "JSON 序列化失败"))?;

    let key = id.to_string();

    let mut record = FutureRecord::<str, str>::to(topic).key(&key);

    if let Some(body) = body.as_deref() {
        record = record.payload(body);
    }

    let delivery = producer
        .send(record, Duration::from_secs(5))
        .await
        .map_err(|(e, _)| svc_err_internal(e, "Kafka 消息发送失败"))?;

    log::info!(
        "📤 Kafka 消息发送成功: topic={}, key={}, partition={}, offset={}",
        topic,
        key,
        delivery.partition,
        delivery.offset
    );

    Ok(())
}

/// 发送 JSON 消息（gRPC）
pub async fn grpc_send_json<T>(
    producer: &KafkaProducer,
    topic: &str,
    id: &Uuid,
    payload: &Option<T>,
) -> Result<(), Status>
where
    T: Serialize,
{
    send_json(producer, topic, id, payload)
        .await
        .map_err(|e| grpc_err_internal(e, "Kafka 消息发送失败"))
}

/// 批量发送 JSON 消息
pub async fn batch_send_json<T>(
    producer: &KafkaProducer,
    topic: &str,
    payloads: &HashMap<Uuid, Option<T>>,
) -> Result<(), ApiError>
where
    T: Serialize,
{
    if payloads.is_empty() {
        return Ok(());
    }

    let futures = payloads
        .iter()
        .map(|(id, payload)| send_json(producer, topic, id, payload));

    try_join_all(futures).await?;

    Ok(())
}

/// 批量发送 JSON 消息（gRPC）
pub async fn grpc_batch_send_json<T>(
    producer: &KafkaProducer,
    topic: &str,
    payloads: &HashMap<Uuid, Option<T>>,
) -> Result<(), Status>
where
    T: Serialize,
{
    batch_send_json(producer, topic, payloads)
        .await
        .map_err(|e| grpc_err_internal(e, "Kafka 消息批量发送失败"))
}
