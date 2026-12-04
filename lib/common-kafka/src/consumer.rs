use std::{future::Future, time::Duration};

use futures::StreamExt;
use log::{error, info, warn};
use rdkafka::{
    consumer::{CommitMode, Consumer, StreamConsumer},
    message::Message,
    ClientConfig,
};
use serde::de::DeserializeOwned;
use tokio::time::sleep;

/// 最大处理次数（包含首次处理）
const MAX_ATTEMPTS: usize = 3;

/// 消息重试间隔
const RETRY_INTERVAL: Duration = Duration::from_secs(3);

/// Kafka 消费者
pub type KafkaConsumer = StreamConsumer;

/// 创建 Kafka 消费者
pub fn build_consumer(
    bootstrap_servers: &str,
    group_id: &str,
) -> Result<KafkaConsumer, rdkafka::error::KafkaError> {
    ClientConfig::new()
        // Kafka Broker 地址，多个地址使用逗号分隔
        .set("bootstrap.servers", bootstrap_servers)
        // 消费者组 ID，同组消费者共享分区，不同组独立消费
        .set("group.id", group_id)
        // 禁用自动提交 Offset，由业务处理成功后手动提交
        .set("enable.auto.commit", "false")
        // 禁用自动存储 Offset，避免消息尚未处理成功就更新本地消费进度
        .set("enable.auto.offset.store", "false")
        // 当不存在有效的已提交 Offset 时，从分区最早的可用消息开始消费
        .set("auto.offset.reset", "earliest")
        .create()
}

/// 订阅 JSON 消息
pub async fn subscribe_json<T, F, Fut>(
    consumer: KafkaConsumer,
    topics: &[&str],
    handler: F,
) -> Result<(), String>
where
    T: DeserializeOwned + Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<(), String>> + Send,
{
    consumer.subscribe(topics).map_err(|e| e.to_string())?;

    info!("Kafka 消费者订阅成功: topics={:?}", topics);

    let mut stream = consumer.stream();

    while let Some(message) = stream.next().await {
        let message = match message {
            Ok(message) => message,
            Err(err) => {
                error!("Kafka 消息读取失败: {}", err);
                sleep(RETRY_INTERVAL).await;
                continue;
            }
        };

        let context = format!(
            "topic={}, partition={}, offset={}",
            message.topic(),
            message.partition(),
            message.offset(),
        );

        let payload = message
            .payload()
            .ok_or_else(|| format!("Kafka 消息内容为空: {}", context))?;

        for attempt in 1..=MAX_ATTEMPTS {
            let data: T = serde_json::from_slice(payload)
                .map_err(|err| format!("Kafka 消息反序列化失败: {}, error={}", context, err,))?;

            match handler(data).await {
                Ok(()) => break,
                Err(err) if attempt == MAX_ATTEMPTS => {
                    return Err(format!(
                        "Kafka 消息处理失败，已达到最大处理次数: {}, error={}",
                        context, err,
                    ));
                }
                Err(err) => {
                    warn!(
                        "Kafka 消息处理失败，即将重试: {}, attempt={}/{}, error={}",
                        context, attempt, MAX_ATTEMPTS, err,
                    );

                    sleep(RETRY_INTERVAL).await;
                }
            }
        }

        consumer
            .commit_message(&message, CommitMode::Sync)
            .map_err(|err| format!("Kafka Offset 提交失败: {}, error={}", context, err,))?;
    }

    Ok(())
}
