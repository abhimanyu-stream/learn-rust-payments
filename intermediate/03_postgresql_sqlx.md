# PostgreSQL with SQLx — Payment Domain

## Overview
SQLx is the go-to async database library for Rust. It provides compile-time verified SQL queries, async support via Tokio, and works perfectly with PostgreSQL for payment systems.

---

## Setup

```toml
[dependencies]
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono", "migrate"] }
tokio = { version = "1", features = ["full"] }
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
dotenvy = "0.15"
```

Install the SQLx CLI for migrations:
```bash
cargo install sqlx-cli --no-default-features --features rustls,postgres
```

---

## Database Schema for Payments

```sql
-- migrations/001_create_payments.sql

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TYPE payment_status AS ENUM (
    'pending',
    'processing',
    'succeeded',
    'failed',
    'cancelled',
    'refunded'
);

CREATE TYPE payment_method AS ENUM (
    'card',
    'bank_transfer',
    'wallet',
    'upi'
);

CREATE TABLE merchants (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        TEXT NOT NULL,
    email       TEXT UNIQUE NOT NULL,
    api_key     TEXT UNIQUE NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE payments (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    merchant_id     UUID NOT NULL REFERENCES merchants(id),
    amount          BIGINT NOT NULL CHECK (amount > 0),   -- stored in minor units (cents)
    currency        CHAR(3) NOT NULL,
    status          payment_status NOT NULL DEFAULT 'pending',
    payment_method  payment_method,
    description     TEXT,
    metadata        JSONB,
    idempotency_key TEXT UNIQUE,
    gateway_id      TEXT,                                 -- external gateway reference
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE refunds (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    payment_id  UUID NOT NULL REFERENCES payments(id),
    amount      BIGINT NOT NULL CHECK (amount > 0),
    reason      TEXT,
    status      TEXT NOT NULL DEFAULT 'pending',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_payments_merchant_id ON payments(merchant_id);
CREATE INDEX idx_payments_status ON payments(status);
CREATE INDEX idx_payments_created_at ON payments(created_at DESC);
CREATE INDEX idx_payments_idempotency_key ON payments(idempotency_key);
```

---

## Connecting to PostgreSQL

```rust
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Duration::from_secs(600))
        .max_lifetime(Duration::from_secs(1800))
        .connect(database_url)
        .await
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let pool = create_pool(&database_url).await
        .expect("Failed to connect to database");

    println!("Connected to database");
}
```

---

## Defining Models

```rust
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub merchant_id: Uuid,
    pub amount: i64,          // minor units (cents)
    pub currency: String,
    pub status: String,
    pub payment_method: Option<String>,
    pub description: Option<String>,
    pub idempotency_key: Option<String>,
    pub gateway_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Refund {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub amount: i64,
    pub reason: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

// DTO for creating a payment
#[derive(Debug, Deserialize)]
pub struct CreatePaymentDto {
    pub merchant_id: Uuid,
    pub amount: i64,
    pub currency: String,
    pub payment_method: Option<String>,
    pub description: Option<String>,
    pub idempotency_key: Option<String>,
}
```

---

## Repository Pattern

The repository pattern keeps database logic separate from business logic — essential for testable payment systems.

```rust
use sqlx::PgPool;
use uuid::Uuid;

pub struct PaymentRepository {
    pool: PgPool,
}

impl PaymentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // INSERT — create a new payment
    pub async fn create(&self, dto: &CreatePaymentDto) -> Result<Payment, sqlx::Error> {
        let payment = sqlx::query_as!(
            Payment,
            r#"
            INSERT INTO payments (merchant_id, amount, currency, payment_method, description, idempotency_key)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
            dto.merchant_id,
            dto.amount,
            dto.currency,
            dto.payment_method,
            dto.description,
            dto.idempotency_key
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(payment)
    }

    // SELECT by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Payment>, sqlx::Error> {
        let payment = sqlx::query_as!(
            Payment,
            r#"SELECT * FROM payments WHERE id = $1"#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(payment)
    }

    // SELECT by idempotency key — critical for payment deduplication
    pub async fn find_by_idempotency_key(
        &self,
        key: &str,
    ) -> Result<Option<Payment>, sqlx::Error> {
        let payment = sqlx::query_as!(
            Payment,
            r#"SELECT * FROM payments WHERE idempotency_key = $1"#,
            key
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(payment)
    }

    // SELECT with filters and pagination
    pub async fn list(
        &self,
        merchant_id: Uuid,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Payment>, sqlx::Error> {
        // Dynamic query with optional filter
        let payments = sqlx::query_as!(
            Payment,
            r#"
            SELECT * FROM payments
            WHERE merchant_id = $1
              AND ($2::TEXT IS NULL OR status::TEXT = $2)
            ORDER BY created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            merchant_id,
            status,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(payments)
    }

    // UPDATE status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: &str,
        gateway_id: Option<&str>,
    ) -> Result<Payment, sqlx::Error> {
        let payment = sqlx::query_as!(
            Payment,
            r#"
            UPDATE payments
            SET status = $2, gateway_id = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
            id,
            status,
            gateway_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(payment)
    }

    // Aggregate — total revenue for a merchant
    pub async fn total_revenue(
        &self,
        merchant_id: Uuid,
    ) -> Result<i64, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT COALESCE(SUM(amount), 0) AS total
            FROM payments
            WHERE merchant_id = $1 AND status = 'succeeded'
            "#,
            merchant_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(row.total.unwrap_or(0))
    }
}
```

---

## Transactions — Critical for Payment Integrity

Transactions ensure that related operations either all succeed or all fail. This is non-negotiable in payment systems.

```rust
pub async fn process_refund(
    pool: &PgPool,
    payment_id: Uuid,
    refund_amount: i64,
    reason: Option<&str>,
) -> Result<Refund, sqlx::Error> {
    // Begin transaction
    let mut tx = pool.begin().await?;

    // 1. Lock the payment row for update (prevents concurrent refunds)
    let payment = sqlx::query_as!(
        Payment,
        r#"SELECT * FROM payments WHERE id = $1 FOR UPDATE"#,
        payment_id
    )
    .fetch_one(&mut *tx)
    .await?;

    // 2. Business rule: only succeeded payments can be refunded
    if payment.status != "succeeded" {
        return Err(sqlx::Error::RowNotFound); // Use custom error in real code
    }

    // 3. Business rule: refund cannot exceed original amount
    let existing_refunds: i64 = sqlx::query_scalar!(
        r#"SELECT COALESCE(SUM(amount), 0) FROM refunds WHERE payment_id = $1"#,
        payment_id
    )
    .fetch_one(&mut *tx)
    .await?
    .unwrap_or(0);

    if existing_refunds + refund_amount > payment.amount {
        return Err(sqlx::Error::RowNotFound); // Use custom error in real code
    }

    // 4. Create refund record
    let refund = sqlx::query_as!(
        Refund,
        r#"
        INSERT INTO refunds (payment_id, amount, reason, status)
        VALUES ($1, $2, $3, 'pending')
        RETURNING *
        "#,
        payment_id,
        refund_amount,
        reason
    )
    .fetch_one(&mut *tx)
    .await?;

    // 5. Update payment status if fully refunded
    if existing_refunds + refund_amount == payment.amount {
        sqlx::query!(
            r#"UPDATE payments SET status = 'refunded', updated_at = NOW() WHERE id = $1"#,
            payment_id
        )
        .execute(&mut *tx)
        .await?;
    }

    // 6. Commit — all or nothing
    tx.commit().await?;

    Ok(refund)
}
```

---

## Idempotency Pattern

Idempotency prevents duplicate payments when clients retry requests. This is a core payment system requirement.

```rust
pub async fn create_payment_idempotent(
    pool: &PgPool,
    dto: &CreatePaymentDto,
) -> Result<(Payment, bool), sqlx::Error> {
    // Check if we've seen this idempotency key before
    if let Some(key) = &dto.idempotency_key {
        let existing = sqlx::query_as!(
            Payment,
            r#"SELECT * FROM payments WHERE idempotency_key = $1"#,
            key
        )
        .fetch_optional(pool)
        .await?;

        if let Some(payment) = existing {
            // Return existing payment — idempotent response
            return Ok((payment, false)); // false = not newly created
        }
    }

    // Create new payment
    let payment = sqlx::query_as!(
        Payment,
        r#"
        INSERT INTO payments (merchant_id, amount, currency, payment_method, description, idempotency_key)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING *
        "#,
        dto.merchant_id,
        dto.amount,
        dto.currency,
        dto.payment_method,
        dto.description,
        dto.idempotency_key
    )
    .fetch_one(pool)
    .await?;

    Ok((payment, true)) // true = newly created
}
```

---

## Migrations

```bash
# Create a new migration
sqlx migrate add create_payments

# Run all pending migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert

# Check migration status
sqlx migrate info
```

Run migrations at startup in your app:

```rust
#[tokio::main]
async fn main() {
    let pool = create_pool(&database_url).await.unwrap();

    // Run migrations automatically on startup
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    println!("Migrations applied");
}
```

---

## Testing with a Real Database

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    // Use a test database — set TEST_DATABASE_URL in .env.test
    async fn setup_test_pool() -> PgPool {
        let url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://user:pass@localhost/payments_test".to_string());
        let pool = create_pool(&url).await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }

    #[sqlx::test]
    async fn test_create_payment(pool: PgPool) {
        let repo = PaymentRepository::new(pool);

        let dto = CreatePaymentDto {
            merchant_id: Uuid::new_v4(),
            amount: 5000,
            currency: "USD".to_string(),
            payment_method: Some("card".to_string()),
            description: Some("Test payment".to_string()),
            idempotency_key: Some("test-key-001".to_string()),
        };

        let payment = repo.create(&dto).await.unwrap();

        assert_eq!(payment.amount, 5000);
        assert_eq!(payment.currency, "USD");
        assert_eq!(payment.status, "pending");
    }

    #[sqlx::test]
    async fn test_idempotency(pool: PgPool) {
        let dto = CreatePaymentDto {
            merchant_id: Uuid::new_v4(),
            amount: 1000,
            currency: "EUR".to_string(),
            payment_method: None,
            description: None,
            idempotency_key: Some("idem-key-abc".to_string()),
        };

        let (p1, created1) = create_payment_idempotent(&pool, &dto).await.unwrap();
        let (p2, created2) = create_payment_idempotent(&pool, &dto).await.unwrap();

        assert!(created1);
        assert!(!created2);
        assert_eq!(p1.id, p2.id); // Same payment returned
    }
}
```

---

## Key Takeaways

1. **`query_as!` macro** — compile-time SQL verification, maps rows to structs
2. **Transactions** — wrap multi-step operations; use `FOR UPDATE` to lock rows
3. **Idempotency** — always check idempotency keys before inserting payments
4. **Connection pooling** — tune `max_connections` based on your load
5. **Migrations** — version-control your schema with `sqlx migrate`
6. **Repository pattern** — keeps SQL out of business logic, makes testing easier

---

## Next Steps
- `04_error_handling_patterns.md` — production error handling with `thiserror` and `anyhow`
- `05_testing_strategies.md` — unit, integration, and property-based testing
