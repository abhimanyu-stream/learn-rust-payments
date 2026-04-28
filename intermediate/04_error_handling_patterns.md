# Error Handling Patterns for Payment Systems

## Overview
Payment systems demand precise, structured error handling. A vague "something went wrong" is unacceptable when money is involved. This module covers production-grade error handling using `thiserror`, `anyhow`, and custom domain error types.

---

## Setup

```toml
[dependencies]
thiserror = "1"
anyhow = "1"
serde = { version = "1", features = ["derive"] }
```

---

## The Two Libraries You Need

| Library | Use Case |
|---------|----------|
| `thiserror` | Define structured error types in libraries and domain code |
| `anyhow` | Propagate errors in application/binary code where you don't care about the type |

---

## Domain Error Types with `thiserror`

```rust
use thiserror::Error;
use uuid::Uuid;

// Top-level payment domain error
#[derive(Debug, Error)]
pub enum PaymentError {
    #[error("Payment {0} not found")]
    NotFound(Uuid),

    #[error("Insufficient funds: required {required}, available {available}")]
    InsufficientFunds { required: i64, available: i64 },

    #[error("Payment {0} is in status '{1}' and cannot be {2}")]
    InvalidStatusTransition(Uuid, String, String),

    #[error("Refund amount {refund} exceeds original payment amount {original}")]
    RefundExceedsPayment { refund: i64, original: i64 },

    #[error("Duplicate payment: idempotency key '{0}' already used")]
    DuplicateIdempotencyKey(String),

    #[error("Currency mismatch: expected {expected}, got {got}")]
    CurrencyMismatch { expected: String, got: String },

    #[error("Gateway error: {0}")]
    GatewayError(#[from] GatewayError),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Validation error: {0}")]
    ValidationError(String),
}

// Gateway-specific errors
#[derive(Debug, Error)]
pub enum GatewayError {
    #[error("Gateway '{gateway}' declined: {reason}")]
    Declined { gateway: String, reason: String },

    #[error("Gateway '{0}' is unavailable")]
    Unavailable(String),

    #[error("Gateway timeout after {0}ms")]
    Timeout(u64),

    #[error("Invalid card: {0}")]
    InvalidCard(String),

    #[error("3DS authentication required")]
    AuthenticationRequired,
}

// Validation errors
#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Amount must be positive, got {0}")]
    InvalidAmount(i64),

    #[error("Currency '{0}' is not supported")]
    UnsupportedCurrency(String),

    #[error("Field '{field}' is required")]
    RequiredField { field: String },

    #[error("Field '{field}' exceeds max length of {max}")]
    FieldTooLong { field: String, max: usize },
}
```

---

## HTTP Error Mapping

Map domain errors to HTTP responses cleanly:

```rust
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiErrorResponse {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl IntoResponse for PaymentError {
    fn into_response(self) -> Response {
        let (status, code, message, details) = match &self {
            PaymentError::NotFound(id) => (
                StatusCode::NOT_FOUND,
                "payment_not_found",
                self.to_string(),
                None,
            ),
            PaymentError::InsufficientFunds { required, available } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "insufficient_funds",
                self.to_string(),
                Some(serde_json::json!({
                    "required": required,
                    "available": available
                })),
            ),
            PaymentError::InvalidStatusTransition(_, _, _) => (
                StatusCode::CONFLICT,
                "invalid_status_transition",
                self.to_string(),
                None,
            ),
            PaymentError::DuplicateIdempotencyKey(_) => (
                StatusCode::CONFLICT,
                "duplicate_idempotency_key",
                self.to_string(),
                None,
            ),
            PaymentError::GatewayError(GatewayError::Declined { .. }) => (
                StatusCode::PAYMENT_REQUIRED,
                "payment_declined",
                self.to_string(),
                None,
            ),
            PaymentError::GatewayError(GatewayError::Unavailable(_)) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "gateway_unavailable",
                self.to_string(),
                None,
            ),
            PaymentError::ValidationError(_) => (
                StatusCode::BAD_REQUEST,
                "validation_error",
                self.to_string(),
                None,
            ),
            PaymentError::DatabaseError(_) => {
                // Don't leak DB details to clients
                tracing::error!("Database error: {}", self);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "An internal error occurred".to_string(),
                    None,
                )
            }
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "An internal error occurred".to_string(),
                None,
            ),
        };

        let body = Json(ApiErrorResponse {
            code: code.to_string(),
            message,
            details,
        });

        (status, body).into_response()
    }
}
```

---

## The `?` Operator and Error Propagation

```rust
// Without ? — verbose
pub async fn get_payment(pool: &PgPool, id: Uuid) -> Result<Payment, PaymentError> {
    let result = sqlx::query_as!(Payment, "SELECT * FROM payments WHERE id = $1", id)
        .fetch_optional(pool)
        .await;

    match result {
        Ok(Some(payment)) => Ok(payment),
        Ok(None) => Err(PaymentError::NotFound(id)),
        Err(e) => Err(PaymentError::DatabaseError(e)),
    }
}

// With ? — clean and idiomatic
pub async fn get_payment(pool: &PgPool, id: Uuid) -> Result<Payment, PaymentError> {
    let payment = sqlx::query_as!(Payment, "SELECT * FROM payments WHERE id = $1", id)
        .fetch_optional(pool)
        .await?                                    // DatabaseError auto-converted via #[from]
        .ok_or(PaymentError::NotFound(id))?;       // None → NotFound

    Ok(payment)
}
```

---

## Status Machine — Enforcing Valid Transitions

Payment status transitions must be validated. Never allow arbitrary status changes.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Processing,
    Succeeded,
    Failed,
    Cancelled,
    Refunded,
}

impl PaymentStatus {
    pub fn can_transition_to(&self, next: &PaymentStatus) -> bool {
        use PaymentStatus::*;
        matches!(
            (self, next),
            (Pending, Processing)
                | (Pending, Cancelled)
                | (Processing, Succeeded)
                | (Processing, Failed)
                | (Succeeded, Refunded)
        )
    }

    pub fn transition_to(
        &self,
        next: PaymentStatus,
        payment_id: Uuid,
    ) -> Result<PaymentStatus, PaymentError> {
        if self.can_transition_to(&next) {
            Ok(next)
        } else {
            Err(PaymentError::InvalidStatusTransition(
                payment_id,
                format!("{:?}", self),
                format!("{:?}", next),
            ))
        }
    }
}

// Usage
pub async fn capture_payment(
    pool: &PgPool,
    payment_id: Uuid,
) -> Result<Payment, PaymentError> {
    let payment = get_payment(pool, payment_id).await?;

    let current_status: PaymentStatus = serde_json::from_str(
        &format!("\"{}\"", payment.status)
    ).map_err(|_| PaymentError::ValidationError("Invalid status".to_string()))?;

    // Validate transition
    current_status.transition_to(PaymentStatus::Succeeded, payment_id)?;

    // Update in DB
    let updated = sqlx::query_as!(
        Payment,
        r#"UPDATE payments SET status = 'succeeded', updated_at = NOW() WHERE id = $1 RETURNING *"#,
        payment_id
    )
    .fetch_one(pool)
    .await?;

    Ok(updated)
}
```

---

## Error Context with `anyhow`

Use `anyhow` in application/binary code to add context to errors:

```rust
use anyhow::{Context, Result};

async fn run_payment_job(pool: &PgPool, payment_id: Uuid) -> Result<()> {
    let payment = get_payment(pool, payment_id)
        .await
        .with_context(|| format!("Failed to fetch payment {}", payment_id))?;

    process_with_gateway(&payment)
        .await
        .with_context(|| format!("Gateway processing failed for payment {}", payment_id))?;

    Ok(())
}
```

---

## Logging Errors Correctly

```rust
use tracing::{error, warn, info, instrument};

#[instrument(skip(pool), fields(payment_id = %id))]
pub async fn process_payment(pool: &PgPool, id: Uuid) -> Result<Payment, PaymentError> {
    info!("Processing payment");

    let payment = get_payment(pool, id).await.map_err(|e| {
        error!(error = %e, "Failed to fetch payment");
        e
    })?;

    match charge_gateway(&payment).await {
        Ok(gateway_id) => {
            info!(gateway_id = %gateway_id, "Payment succeeded");
            update_status(pool, id, "succeeded", Some(&gateway_id)).await
        }
        Err(GatewayError::Declined { reason, .. }) => {
            warn!(reason = %reason, "Payment declined by gateway");
            update_status(pool, id, "failed", None).await?;
            Err(PaymentError::GatewayError(GatewayError::Declined {
                gateway: "stripe".to_string(),
                reason,
            }))
        }
        Err(e) => {
            error!(error = %e, "Gateway error");
            Err(PaymentError::GatewayError(e))
        }
    }
}
```

---

## Retry Logic for Transient Errors

```rust
use std::time::Duration;
use tokio::time::sleep;

pub async fn with_retry<F, Fut, T, E>(
    operation: F,
    max_attempts: u32,
    base_delay: Duration,
) -> Result<T, E>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::fmt::Debug,
{
    let mut attempt = 0;

    loop {
        attempt += 1;
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) if attempt >= max_attempts => {
                tracing::error!("All {} attempts failed: {:?}", max_attempts, e);
                return Err(e);
            }
            Err(e) => {
                let delay = base_delay * 2u32.pow(attempt - 1); // exponential backoff
                tracing::warn!(
                    "Attempt {}/{} failed: {:?}. Retrying in {:?}",
                    attempt, max_attempts, e, delay
                );
                sleep(delay).await;
            }
        }
    }
}

// Usage
let result = with_retry(
    || charge_gateway(&payment),
    3,
    Duration::from_millis(100),
).await;
```

---

## Exercises

### Exercise 1: Error Hierarchy
Define a complete error hierarchy for a parking payment system:
- `ParkingError` (top-level)
- `SessionError` (session not found, already ended, etc.)
- `VehicleError` (invalid plate, not registered)
- `PaymentError` (declined, insufficient funds)

### Exercise 2: Status Machine
Implement a parking session state machine:
- States: `Active`, `GracePeriod`, `Overstay`, `Ended`, `Disputed`
- Enforce valid transitions with descriptive errors

### Exercise 3: HTTP Mapping
Map all your parking errors to appropriate HTTP status codes and error response bodies.

---

## Key Takeaways

1. **`thiserror`** for domain errors — structured, typed, descriptive
2. **`#[from]`** for automatic conversion — keeps `?` operator clean
3. **Never leak internal errors** to API clients — log them, return generic messages
4. **Status machines** prevent invalid state transitions — enforce at the type level
5. **Retry with backoff** for transient gateway errors
6. **`#[instrument]`** for automatic tracing context on every function
