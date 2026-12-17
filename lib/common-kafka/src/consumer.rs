use std::{
    future::Future,
    io::{Error, ErrorKind},
    pin::Pin,
    time::Duration,
};

use futures::StreamExt;
use kilnonedre_common_web::{util::error::svc_err_internal, ApiError};
use rdkafka::{
    consumer::{CommitMode, Consumer, StreamConsumer},
    message::Message,
    ClientConfig,
};
use sea_orm::{DatabaseConnection, DatabaseTransaction};
use serde::de::DeserializeOwned;
use tokio::{task::JoinHandle, time::sleep};
use uuid::Uuid;

use crate::util::db_transaction::db_job_transaction;

/// 最大处理次数（包含首次处理）
const MAX_ATTEMPTS: usize = 3;

/// 消息重试间隔
const RETRY_INTERVAL: Duration = Duration::from_secs(3);

/// Kafka 消费者
pub type KafkaConsumer = StreamConsumer;

/// 创建 Kafka 消费者
pub fn build_consumer(bootstrap_servers: &str, group_id: &str) -> Result<KafkaConsumer, ApiError> {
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
        .map_err(|e| svc_err_internal(e, "Kafka Consumer 创建失败"))
}

/// 订阅 JSON 消息
pub async fn subscribe_json<T, F, Fut>(
    consumer: KafkaConsumer,
    topics: &[&str],
    handler: F,
) -> Result<(), ApiError>
where
    T: DeserializeOwned + Send + 'static,
    F: Fn(Uuid, Option<T>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<(), ApiError>> + Send,
{
    consumer
        .subscribe(topics)
        .map_err(|e| svc_err_internal(e, "Kafka 消费者订阅失败"))?;

    log::info!("Kafka 消费者订阅成功: topics={:?}", topics);

    let mut stream = consumer.stream();

    while let Some(message) = stream.next().await {
        let message = match message {
            Ok(message) => message,
            Err(err) => {
                log::error!("Kafka 消息读取失败: {}", err);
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

        let key = message
            .key_view::<str>()
            .transpose()
            .map_err(|err| svc_err_internal(err, "Kafka 消息 Key 解析失败"))?
            .ok_or_else(|| {
                svc_err_internal(
                    Error::new(ErrorKind::InvalidData, context.clone()),
                    "Kafka 消息 Key 为空",
                )
            })?;

        let id = Uuid::parse_str(key)
            .map_err(|err| svc_err_internal(err, "Kafka 消息 Key 不是有效的 UUID"))?;

        let payload = message.payload();

        for attempt in 1..=MAX_ATTEMPTS {
            let data: Option<T> =
                payload
                    .map(serde_json::from_slice)
                    .transpose()
                    .map_err(|err| {
                        log::error!("Kafka 消息反序列化失败: {}", context);
                        svc_err_internal(err, "Kafka 消息反序列化失败")
                    })?;

            match handler(id, data).await {
                Ok(()) => break,
                Err(err) if attempt == MAX_ATTEMPTS => {
                    log::error!(
                        "Kafka 消息处理失败，已达到最大处理次数: {}, error={:?}",
                        context,
                        err,
                    );

                    return Err(err);
                }
                Err(err) => {
                    log::warn!(
                        "Kafka 消息处理失败，即将重试: {}, attempt={}/{}, error={:?}",
                        context,
                        attempt,
                        MAX_ATTEMPTS,
                        err,
                    );

                    sleep(RETRY_INTERVAL).await;
                }
            }
        }

        consumer
            .commit_message(&message, CommitMode::Sync)
            .map_err(|err| {
                log::error!("Kafka Offset 提交失败: {}", context);
                svc_err_internal(err, "Kafka Offset 提交失败")
            })?;
    }

    Ok(())
}

/// 启动 JSON 消息消费者
pub fn spawn_json_consumer<T, F>(
    db: &DatabaseConnection,
    bootstrap_servers: &str,
    group_id: &str,
    topics: &[&'static str],
    handler: F,
) -> JoinHandle<()>
where
    T: DeserializeOwned + Send + 'static,
    F: for<'a> Fn(
            &'a DatabaseTransaction,
            Uuid,
            Option<T>,
        ) -> Pin<Box<dyn Future<Output = Result<(), ApiError>> + Send + 'a>>
        + Send
        + Sync
        + Clone
        + 'static,
{
    let db = db.clone();
    let bootstrap_servers = bootstrap_servers.to_owned();
    let group_id = group_id.to_owned();
    let topics = topics.to_vec();

    tokio::spawn(async move {
        let result = async {
            let consumer = build_consumer(&bootstrap_servers, &group_id)?;

            subscribe_json::<T, _, _>(consumer, &topics, move |id, data| {
                let db = db.clone();
                let handler = handler.clone();

                async move { db_job_transaction(&db, |txn| handler(txn, id, data)).await }
            })
            .await
        }
        .await;

        if let Err(err) = result {
            log::error!("Kafka 消费者异常退出: topics={:?}, error={:?}", topics, err);
        }
    })
}
