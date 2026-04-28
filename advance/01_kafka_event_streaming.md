# Kafka Event Streaming for Payment Systems

## Overview
Kafka is the backbone of event-driven payment architectures. Payment events (created, succeeded, failed, refunded) flow through Kafka to downstream services — fraud detection, notifications, reconciliation, analytics. This module covers Kafka integration in Rust using `rdkafka`.

---

## Setup

```toml
[dependencies]
rdkafka = { version = "0.36", features = ["cmake-build"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
tracing = "0.1"
```

---

## Payment Event Schema

Define all payment events as a typed enum — every event that flows through Kafka:

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type", rename_all = "snake_case")]
pub enum PaymentEvent {
    PaymentCreated(PaymentCreatedEvent),
    PaymentProcessing(PaymentProcessingEvent),
    PaymentSucceeded(PaymentSucceededEvent),
    PaymentFailed(PaymentFailedEvent),
    PaymentRefunded(PaymentRefundedEvent),
    PaymentCancelled(PaymentCancelledEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentCreatedEvent {
    pub event_id: Uuid,
    pub payment_id: Uuid,
    pub merchant_id: Uuid,
    pub amount: i64,
    pub currency: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentSucceededEvent {
    pub event_id: Uuid,
    pub payment_id: Uuid,
    pub merchant_id: Uuid,
    pub amount: i64,
    pub currency: String,
    pub gateway_id: String,
    pub succeeded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentFailedEvent {
    pub event_id: Uuid,
    pub payment_id: Uuid,
    pub merchant_id: Uuid,
    pub amount: i64,
    pub failure_reason: String,
    pub failed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRefundedEvent {
    pub event_id: Uuid,
    pub payment_id: Uuid,
    pub refund_id: Uuid,
    pub amount: i64,
    pub reason: Option<String>,
    pub refunded_at: DateTime<Utc>,
}

// Envelope wraps every event with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub id: Uuid,
    pub source: String,       // "payment-service"
    pub version: String,      // "1.0"
    pub payload: PaymentEvent,
    pub timestamp: DateTime<Utc>,
}
```

---

## Producer — Publishing Payment Events

```rust
use rdkafka::{
    config::ClientConfig,
    producer::{FutureProducer, FutureRecord},
    util::Timeout,
};
use std::time::Duration;

pub struct PaymentEventProducer {
    producer: FutureProducer,
    topic: String,
}

impl PaymentEventProducer {
    pub fn new(brokers: &str, topic: &str) -> Result<Self, rdkafka::error::KafkaError> {
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "5000")
            .set("acks", "all")                    // Wait for all replicas
            .set("retries", "3")
            .set("retry.backoff.ms", "100")
            .set("enable.idempotence", "true")     // Exactly-once producer
            .create()?;

        Ok(Self {
            producer,
            topic: topic.to_string(),
        })
    }

    pub async fn publish(
        &self,
        payment_id: Uuid,
        event: PaymentEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let envelope = EventEnvelope {
            id: Uuid::new_v4(),
            source: "payment-service".to_string(),
            version: "1.0".to_string(),
            payload: event,
            timestamp: Utc::now(),
        };

        let payload = serde_json::to_string(&envelope)?;
        let key = payment_id.to_string();

        // Use payment_id as the key — ensures all events for a payment
        // go to the same partition (ordering guarantee)
        self.producer
            .send(
                FutureRecord::to(&self.topic)
                    .payload(&payload)
                    .key(&key),
                Timeout::After(Duration::from_secs(5)),
            )
            .await
            .map_err(|(err, _)| err)?;

        tracing::info!(
            payment_id = %payment_id,
            "Published payment event"
        );

        Ok(())
    }
}

// Usage in payment service
pub async fn process_payment_and_publish(
    pool: &PgPool,
    producer: &PaymentEventProducer,
    payment_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    // Update DB
    let payment = update_payment_status(pool, payment_id, "succeeded").await?;

    // Publish event
    producer.publish(
        payment_id,
        PaymentEvent::PaymentSucceeded(PaymentSucceededEvent {
            event_id: Uuid::new_v4(),
            payment_id,
            merchant_id: payment.merchant_id,
            amount: payment.amount,
            currency: payment.currency,
            gateway_id: payment.gateway_id.unwrap_or_default(),
            succeeded_at: Utc::now(),
        }),
    ).await?;

    Ok(())
}
```

---

## Consumer — Processing Payment Events

```rust
use rdkafka::{
    config::ClientConfig,
    consumer::{CommitMode, Consumer, StreamConsumer},
    message::Message,
};
use futures::StreamExt;

pub struct PaymentEventConsumer {
    consumer: StreamConsumer,
}

impl PaymentEventConsumer {
    pub fn new(
        brokers: &str,
        group_id: &str,
        topics: &[&str],
    ) -> Result<Self, rdkafka::error::KafkaError> {
        let consumer: StreamConsumer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("group.id", group_id)
            .set("enable.auto.commit", "false")    // Manual commit for reliability
            .set("auto.offset.reset", "earliest")
            .set("session.timeout.ms", "6000")
            .create()?;

        consumer.subscribe(topics)?;

        Ok(Self { consumer })
    }

    pub async fn run<H>(&self, handler: H) -> Result<(), Box<dyn std::error::Error>>
    where
        H: EventHandler,
    {
        let mut stream = self.consumer.stream();

        while let Some(message) = stream.next().await {
            match message {
                Ok(msg) => {
                    let payload = match msg.payload_view::<str>() {
                        Some(Ok(s)) => s,
                        Some(Err(e)) => {
                            tracing::error!("Failed to decode message: {}", e);
                            continue;
                        }
                        None => continue,
                    };

                    match serde_json::from_str::<EventEnvelope>(payload) {
                        Ok(envelope) => {
                            if let Err(e) = handler.handle(envelope).await {
                                tracing::error!("Handler error: {}", e);
                                // Don't commit — message will be reprocessed
                                continue;
                            }
                            // Commit only after successful processing
                            self.consumer.commit_message(&msg, CommitMode::Async)?;
                        }
                        Err(e) => {
                            tracing::error!("Failed to deserialize event: {}", e);
                            // Commit bad messages to avoid infinite loop
                            // In production: send to dead-letter queue
                            self.consumer.commit_message(&msg, CommitMode::Async)?;
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("Kafka error: {}", e);
                }
            }
        }

        Ok(())
    }
}

// Handler trait — implement for each downstream service
#[async_trait::async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, envelope: EventEnvelope) -> Result<(), Box<dyn std::error::Error>>;
}

// Example: Notification service handler
pub struct NotificationHandler {
    email_client: EmailClient,
}

#[async_trait::async_trait]
impl EventHandler for NotificationHandler {
    async fn handle(&self, envelope: EventEnvelope) -> Result<(), Box<dyn std::error::Error>> {
        match envelope.payload {
            PaymentEvent::PaymentSucceeded(event) => {
                tracing::info!(payment_id = %event.payment_id, "Sending success notification");
                self.email_client.send_payment_receipt(event).await?;
            }
            PaymentEvent::PaymentFailed(event) => {
                tracing::warn!(payment_id = %event.payment_id, "Sending failure notification");
                self.email_client.send_payment_failed(event).await?;
            }
            _ => {
                // Ignore other events
            }
        }
        Ok(())
    }
}
```

---

## Outbox Pattern — Guaranteed Event Delivery

The outbox pattern ensures events are published even if the service crashes after writing to the DB but before publishing to Kafka.

```sql
-- Add to migrations
CREATE TABLE payment_outbox (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    payment_id  UUID NOT NULL,
    event_type  TEXT NOT NULL,
    payload     JSONB NOT NULL,
    published   BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

```rust
// Write to DB and outbox in the same transaction
pub async fn create_payment_with_outbox(
    pool: &PgPool,
    dto: &CreatePaymentDto,
) -> Result<Payment, sqlx::Error> {
    let mut tx = pool.begin().await?;

    // 1. Create payment
    let payment = sqlx::query_as!(
        Payment,
        r#"INSERT INTO payments (merchant_id, amount, currency) VALUES ($1, $2, $3) RETURNING *"#,
        dto.merchant_id, dto.amount, dto.currency
    )
    .fetch_one(&mut *tx)
    .await?;

    // 2. Write event to outbox (same transaction)
    let event = PaymentEvent::PaymentCreated(PaymentCreatedEvent {
        event_id: Uuid::new_v4(),
        payment_id: payment.id,
        merchant_id: payment.merchant_id,
        amount: payment.amount,
        currency: payment.currency.clone(),
        created_at: Utc::now(),
    });

    sqlx::query!(
        r#"INSERT INTO payment_outbox (payment_id, event_type, payload) VALUES ($1, $2, $3)"#,
        payment.id,
        "payment_created",
        serde_json::to_value(&event).unwrap()
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(payment)
}

// Background worker: poll outbox and publish to Kafka
pub async fn outbox_publisher(pool: &PgPool, producer: &PaymentEventProducer) {
    loop {
        let unpublished = sqlx::query!(
            r#"
            SELECT id, payment_id, payload
            FROM payment_outbox
            WHERE published = FALSE
            ORDER BY created_at
            LIMIT 100
            FOR UPDATE SKIP LOCKED
            "#
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        for row in unpublished {
            let event: PaymentEvent = serde_json::from_value(row.payload).unwrap();

            if producer.publish(row.payment_id, event).await.is_ok() {
                sqlx::query!(
                    "UPDATE payment_outbox SET published = TRUE WHERE id = $1",
                    row.id
                )
                .execute(pool)
                .await
                .ok();
            }
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}
```

---

## Consumer Groups and Partitioning

```
Topic: payment-events
Partitions: 6

Partition 0: payments where payment_id hash % 6 == 0
Partition 1: payments where payment_id hash % 6 == 1
...

Consumer Group A (fraud-detection): 3 consumers → each reads 2 partitions
Consumer Group B (notifications):   2 consumers → each reads 3 partitions
Consumer Group C (reconciliation):  1 consumer  → reads all 6 partitions
```

Using `payment_id` as the Kafka message key ensures all events for a single payment are ordered within a partition.

---

## Exercises

### Exercise 1: Event Producer
Implement a producer that publishes all payment lifecycle events with proper error handling and retries.

### Exercise 2: Fraud Detection Consumer
Build a consumer that:
- Reads `PaymentCreated` events
- Checks if the merchant has more than 10 payments in the last minute
- Publishes a `FraudAlert` event if threshold exceeded

### Exercise 3: Outbox Worker
Implement the full outbox pattern:
- Write to outbox in the same DB transaction as the payment
- Background worker polls and publishes unpublished events
- Handle failures gracefully (retry, dead-letter queue)

---

## Key Takeaways

1. **Use `payment_id` as Kafka key** — guarantees ordering per payment
2. **Manual commit** — only commit after successful processing
3. **Outbox pattern** — prevents lost events on service crash
4. **`enable.idempotence = true`** — prevents duplicate messages from producer retries
5. **Dead-letter queue** — route unparseable messages to a DLQ, don't block the consumer
6. **Consumer groups** — multiple services can independently consume the same events
