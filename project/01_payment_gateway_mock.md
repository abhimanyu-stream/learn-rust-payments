# Project 1: Payment Gateway Mock Service

## Overview
Build a complete mock payment gateway in Rust — a simplified version of Stripe/Braintree. This project ties together everything from basic through advanced: Axum API, PostgreSQL, error handling, idempotency, and event publishing.

**Estimated time:** 2–3 days  
**Difficulty:** Intermediate → Advanced

---

## What You'll Build

A REST API that simulates a payment gateway with:
- Create, capture, cancel, and refund payments
- Idempotency support
- Webhook delivery to merchant endpoints
- Basic fraud rules (velocity checks)
- Prometheus metrics

---

## Project Structure

```
payment-gateway/
├── Cargo.toml
├── .env
├── docker-compose.yml
├── migrations/
│   ├── 001_create_payments.sql
│   ├── 002_create_refunds.sql
│   └── 003_create_webhooks.sql
└── src/
    ├── main.rs
    ├── config.rs
    ├── errors.rs
    ├── models/
    │   ├── mod.rs
    │   ├── payment.rs
    │   └── refund.rs
    ├── repository/
    │   ├── mod.rs
    │   ├── payment_repo.rs
    │   └── refund_repo.rs
    ├── services/
    │   ├── mod.rs
    │   ├── payment_service.rs
    │   ├── fraud_service.rs
    │   └── webhook_service.rs
    ├── handlers/
    │   ├── mod.rs
    │   ├── payments.rs
    │   └── webhooks.rs
    └── middleware/
        ├── mod.rs
        ├── auth.rs
        └── idempotency.rs
```

---

## Cargo.toml

```toml
[package]
name = "payment-gateway"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono", "migrate"] }
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
tower-http = { version = "0.5", features = ["trace", "cors"] }
dotenvy = "0.15"
reqwest = { version = "0.11", features = ["json"] }
hmac = "0.12"
sha2 = "0.10"
hex = "0.4"
validator = { version = "0.16", features = ["derive"] }
```

---

## Step 1: Database Schema

```sql
-- migrations/001_create_payments.sql
CREATE TYPE payment_status AS ENUM (
    'requires_payment_method',
    'requires_confirmation',
    'processing',
    'succeeded',
    'failed',
    'cancelled'
);

CREATE TABLE payments (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    amount              BIGINT NOT NULL CHECK (amount > 0),
    currency            CHAR(3) NOT NULL,
    status              payment_status NOT NULL DEFAULT 'requires_payment_method',
    description         TEXT,
    metadata            JSONB DEFAULT '{}',
    idempotency_key     TEXT UNIQUE,
    failure_code        TEXT,
    failure_message     TEXT,
    captured_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- migrations/002_create_refunds.sql
CREATE TABLE refunds (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    payment_id  UUID NOT NULL REFERENCES payments(id),
    amount      BIGINT NOT NULL CHECK (amount > 0),
    reason      TEXT,
    status      TEXT NOT NULL DEFAULT 'pending',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- migrations/003_create_webhooks.sql
CREATE TABLE webhook_endpoints (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    url         TEXT NOT NULL,
    secret      TEXT NOT NULL,
    events      TEXT[] NOT NULL,
    enabled     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE webhook_deliveries (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    endpoint_id     UUID NOT NULL REFERENCES webhook_endpoints(id),
    event_type      TEXT NOT NULL,
    payload         JSONB NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending',
    attempts        INT NOT NULL DEFAULT 0,
    last_attempt_at TIMESTAMPTZ,
    next_attempt_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

---

## Step 2: Core Models and Errors

```rust
// src/errors.rs
use thiserror::Error;
use uuid::Uuid;
use axum::{response::{IntoResponse, Response}, http::StatusCode, Json};
use serde::Serialize;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Payment {0} not found")]
    PaymentNotFound(Uuid),

    #[error("Refund amount {refund} exceeds available amount {available}")]
    RefundExceedsAmount { refund: i64, available: i64 },

    #[error("Payment {0} cannot be refunded in status '{1}'")]
    InvalidRefundStatus(Uuid, String),

    #[error("Duplicate idempotency key: {0}")]
    DuplicateIdempotencyKey(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Payment declined: {0}")]
    PaymentDeclined(String),

    #[error("Database error")]
    Database(#[from] sqlx::Error),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            AppError::PaymentNotFound(_) => (StatusCode::NOT_FOUND, "payment_not_found"),
            AppError::RefundExceedsAmount { .. } => (StatusCode::UNPROCESSABLE_ENTITY, "refund_exceeds_amount"),
            AppError::InvalidRefundStatus(_, _) => (StatusCode::CONFLICT, "invalid_status"),
            AppError::DuplicateIdempotencyKey(_) => (StatusCode::CONFLICT, "idempotency_conflict"),
            AppError::Validation(_) => (StatusCode::BAD_REQUEST, "validation_error"),
            AppError::PaymentDeclined(_) => (StatusCode::PAYMENT_REQUIRED, "payment_declined"),
            AppError::Database(_) => {
                tracing::error!("DB error: {}", self);
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
            }
        };

        (status, Json(ErrorBody {
            error: code.to_string(),
            message: self.to_string(),
        })).into_response()
    }
}
```

---

## Step 3: Payment Service

```rust
// src/services/payment_service.rs
use sqlx::PgPool;
use uuid::Uuid;
use crate::{errors::AppError, models::payment::*};

pub struct PaymentService {
    pool: PgPool,
}

impl PaymentService {
    pub fn new(pool: PgPool) -> Self { Self { pool } }

    pub async fn create(&self, req: CreatePaymentRequest) -> Result<Payment, AppError> {
        // Check idempotency
        if let Some(ref key) = req.idempotency_key {
            if let Some(existing) = self.find_by_idempotency_key(key).await? {
                return Ok(existing);
            }
        }

        let payment = sqlx::query_as!(
            Payment,
            r#"
            INSERT INTO payments (amount, currency, description, metadata, idempotency_key)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
            req.amount,
            req.currency,
            req.description,
            req.metadata.unwrap_or(serde_json::json!({})),
            req.idempotency_key
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(payment)
    }

    pub async fn confirm(&self, id: Uuid) -> Result<Payment, AppError> {
        let payment = self.get(id).await?;

        // Simulate fraud check
        if payment.amount > 1_000_000 { // > $10,000
            return self.fail(id, "suspected_fraud", "Amount exceeds fraud threshold").await;
        }

        // Simulate 5% decline rate for testing
        if id.as_bytes()[0] % 20 == 0 {
            return self.fail(id, "card_declined", "Your card was declined").await;
        }

        let updated = sqlx::query_as!(
            Payment,
            r#"
            UPDATE payments
            SET status = 'succeeded', captured_at = NOW(), updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(updated)
    }

    pub async fn refund(&self, id: Uuid, amount: Option<i64>, reason: Option<String>) -> Result<Refund, AppError> {
        let mut tx = self.pool.begin().await?;

        let payment = sqlx::query_as!(
            Payment,
            "SELECT * FROM payments WHERE id = $1 FOR UPDATE",
            id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::PaymentNotFound(id))?;

        if payment.status != "succeeded" {
            return Err(AppError::InvalidRefundStatus(id, payment.status));
        }

        let refund_amount = amount.unwrap_or(payment.amount);

        // Check existing refunds
        let already_refunded: i64 = sqlx::query_scalar!(
            "SELECT COALESCE(SUM(amount), 0) FROM refunds WHERE payment_id = $1",
            id
        )
        .fetch_one(&mut *tx)
        .await?
        .unwrap_or(0);

        if already_refunded + refund_amount > payment.amount {
            return Err(AppError::RefundExceedsAmount {
                refund: refund_amount,
                available: payment.amount - already_refunded,
            });
        }

        let refund = sqlx::query_as!(
            Refund,
            "INSERT INTO refunds (payment_id, amount, reason) VALUES ($1, $2, $3) RETURNING *",
            id, refund_amount, reason
        )
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(refund)
    }

    async fn get(&self, id: Uuid) -> Result<Payment, AppError> {
        sqlx::query_as!(Payment, "SELECT * FROM payments WHERE id = $1", id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::PaymentNotFound(id))
    }

    async fn fail(&self, id: Uuid, code: &str, message: &str) -> Result<Payment, AppError> {
        Ok(sqlx::query_as!(
            Payment,
            r#"
            UPDATE payments
            SET status = 'failed', failure_code = $2, failure_message = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
            id, code, message
        )
        .fetch_one(&self.pool)
        .await?)
    }

    async fn find_by_idempotency_key(&self, key: &str) -> Result<Option<Payment>, AppError> {
        Ok(sqlx::query_as!(
            Payment,
            "SELECT * FROM payments WHERE idempotency_key = $1",
            key
        )
        .fetch_optional(&self.pool)
        .await?)
    }
}
```

---

## Step 4: API Handlers

```rust
// src/handlers/payments.rs
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use std::sync::Arc;
use crate::{errors::AppError, models::payment::*, services::payment_service::PaymentService};

pub async fn create_payment(
    State(svc): State<Arc<PaymentService>>,
    Json(req): Json<CreatePaymentRequest>,
) -> Result<(StatusCode, Json<Payment>), AppError> {
    let payment = svc.create(req).await?;
    Ok((StatusCode::CREATED, Json(payment)))
}

pub async fn get_payment(
    State(svc): State<Arc<PaymentService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Payment>, AppError> {
    let payment = svc.get(id).await?;
    Ok(Json(payment))
}

pub async fn confirm_payment(
    State(svc): State<Arc<PaymentService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Payment>, AppError> {
    let payment = svc.confirm(id).await?;
    Ok(Json(payment))
}

pub async fn refund_payment(
    State(svc): State<Arc<PaymentService>>,
    Path(id): Path<Uuid>,
    Json(req): Json<RefundRequest>,
) -> Result<Json<Refund>, AppError> {
    let refund = svc.refund(id, req.amount, req.reason).await?;
    Ok(Json(refund))
}
```

---

## Step 5: Main Entry Point

```rust
// src/main.rs
use axum::{routing::{get, post}, Router};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

mod config;
mod errors;
mod handlers;
mod models;
mod services;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL required");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./migrations").run(&pool).await.expect("Migration failed");

    let payment_svc = Arc::new(services::payment_service::PaymentService::new(pool));

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/v1/payments", post(handlers::payments::create_payment))
        .route("/v1/payments/:id", get(handlers::payments::get_payment))
        .route("/v1/payments/:id/confirm", post(handlers::payments::confirm_payment))
        .route("/v1/payments/:id/refund", post(handlers::payments::refund_payment))
        .with_state(payment_svc)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("Payment Gateway running on http://localhost:3000");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c().await.expect("Failed to install Ctrl+C handler");
    tracing::info!("Shutting down...");
}
```

---

## Testing the API

```bash
# Create a payment
curl -X POST http://localhost:3000/v1/payments \
  -H "Content-Type: application/json" \
  -H "Idempotency-Key: order-123" \
  -d '{"amount": 5000, "currency": "USD", "description": "Parking fee"}'

# Confirm (charge) the payment
curl -X POST http://localhost:3000/v1/payments/{id}/confirm

# Refund
curl -X POST http://localhost:3000/v1/payments/{id}/refund \
  -H "Content-Type: application/json" \
  -d '{"amount": 2500, "reason": "partial_refund"}'
```

---

## Extension Challenges

1. Add webhook delivery — when a payment succeeds, POST to registered endpoints
2. Add a `/v1/payments` list endpoint with pagination and status filter
3. Add Prometheus metrics: payment count, latency histogram, error rate
4. Dockerize and run with `docker-compose up`
5. Write integration tests for the full payment lifecycle

---

## What This Demonstrates to Interviewers

- Rust async web service with Axum
- PostgreSQL with transactions and row locking
- Idempotency implementation
- Domain error types with HTTP mapping
- Clean service/repository separation
- Production patterns: graceful shutdown, migrations, structured logging
