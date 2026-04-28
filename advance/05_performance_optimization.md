# Performance Optimization for Rust Payment Services

## Overview
The Arrive JD calls out "latency, throughput bottlenecks" as recurring operational issues you must identify and fix. This module covers profiling, benchmarking, database query optimization, connection pooling, caching, and async concurrency patterns — all in the context of high-volume payment processing.

---

## 1. Benchmarking with Criterion

Always measure before optimizing. Criterion gives statistically rigorous benchmarks.

```toml
[dev-dependencies]
criterion = { version = "0.5", features = ["async_tokio"] }

[[bench]]
name = "payment_benchmarks"
harness = false
```

```rust
// benches/payment_benchmarks.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use tokio::runtime::Runtime;

fn bench_amount_validation(c: &mut Criterion) {
    c.bench_function("validate_amount_valid", |b| {
        b.iter(|| validate_amount(black_box(5000)))
    });

    c.bench_function("validate_amount_invalid", |b| {
        b.iter(|| validate_amount(black_box(-1)))
    });
}

fn bench_currency_formatting(c: &mut Criterion) {
    let mut group = c.benchmark_group("currency_format");

    for amount in [100i64, 10_000, 1_000_000, 99_999_999].iter() {
        group.bench_with_input(
            BenchmarkId::new("format_usd", amount),
            amount,
            |b, &amount| {
                b.iter(|| format_amount(black_box(amount), black_box("USD")))
            },
        );
    }
    group.finish();
}

fn bench_idempotency_key_hash(c: &mut Criterion) {
    let key = "order-12345-attempt-1";
    c.bench_function("hash_idempotency_key", |b| {
        b.iter(|| hash_idempotency_key(black_box(key)))
    });
}

// Async benchmark — database query
fn bench_payment_lookup(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let pool = rt.block_on(async { create_test_pool().await });

    c.bench_function("payment_lookup_by_id", |b| {
        b.to_async(&rt).iter(|| async {
            let id = uuid::Uuid::new_v4();
            let _ = sqlx::query!("SELECT id FROM payments WHERE id = $1", id)
                .fetch_optional(&pool)
                .await;
        })
    });
}

criterion_group!(
    benches,
    bench_amount_validation,
    bench_currency_formatting,
    bench_idempotency_key_hash,
    bench_payment_lookup,
);
criterion_main!(benches);
```

Run benchmarks:
```bash
cargo bench
# Results saved to target/criterion/
# Open target/criterion/report/index.html for visual report
```

---

## 2. Profiling with `flamegraph`

```bash
# Install
cargo install flamegraph

# Profile your binary (Linux/macOS)
cargo flamegraph --bin payment-service

# On Windows: use cargo-instruments or VS profiler
cargo install cargo-instruments
cargo instruments --bin payment-service --template time
```

What to look for in a payment service flamegraph:
- Wide bars in JSON serialization → switch to `simd-json` or reduce allocations
- Wide bars in DB query → missing index, N+1 query, or slow query
- Wide bars in `clone()` → unnecessary cloning of large structs
- Wide bars in `lock()` → contention on shared state

---

## 3. Database Query Optimization

### Identify Slow Queries

```sql
-- Enable slow query logging in PostgreSQL
ALTER SYSTEM SET log_min_duration_statement = '100'; -- Log queries > 100ms
SELECT pg_reload_conf();

-- Find the slowest queries
SELECT query, calls, mean_exec_time, total_exec_time
FROM pg_stat_statements
ORDER BY mean_exec_time DESC
LIMIT 20;

-- Check for missing indexes
SELECT schemaname, tablename, attname, n_distinct, correlation
FROM pg_stats
WHERE tablename = 'payments'
ORDER BY n_distinct;

-- Check index usage
SELECT indexrelname, idx_scan, idx_tup_read, idx_tup_fetch
FROM pg_stat_user_indexes
WHERE relname = 'payments'
ORDER BY idx_scan DESC;
```

### Fixing N+1 Queries

```rust
// BAD: N+1 — 1 query for sessions + N queries for payments
pub async fn list_sessions_with_payments(pool: &PgPool) -> Vec<SessionWithPayment> {
    let sessions = sqlx::query_as!(Session, "SELECT * FROM parking_sessions LIMIT 100")
        .fetch_all(pool)
        .await
        .unwrap();

    let mut result = vec![];
    for session in sessions {
        // N additional queries!
        let payment = sqlx::query_as!(
            Payment,
            "SELECT * FROM payments WHERE id = $1",
            session.payment_id
        )
        .fetch_optional(pool)
        .await
        .unwrap();

        result.push(SessionWithPayment { session, payment });
    }
    result
}

// GOOD: Single JOIN query
pub async fn list_sessions_with_payments(pool: &PgPool) -> Vec<SessionWithPayment> {
    sqlx::query_as!(
        SessionWithPayment,
        r#"
        SELECT
            s.id AS session_id,
            s.vehicle_plate,
            s.started_at,
            s.ended_at,
            s.status AS session_status,
            p.id AS payment_id,
            p.amount,
            p.currency,
            p.status AS payment_status
        FROM parking_sessions s
        LEFT JOIN payments p ON p.id = s.payment_id
        ORDER BY s.created_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(pool)
    .await
    .unwrap()
}
```

### Pagination — Keyset vs Offset

```rust
// BAD: OFFSET pagination — gets slower as offset grows
// OFFSET 10000 means DB scans 10000 rows and discards them
pub async fn list_payments_offset(pool: &PgPool, page: i64) -> Vec<Payment> {
    let offset = page * 50;
    sqlx::query_as!(
        Payment,
        "SELECT * FROM payments ORDER BY created_at DESC LIMIT 50 OFFSET $1",
        offset
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

// GOOD: Keyset (cursor) pagination — O(log n) regardless of page
pub async fn list_payments_keyset(
    pool: &PgPool,
    cursor: Option<(chrono::DateTime<chrono::Utc>, uuid::Uuid)>,
) -> Vec<Payment> {
    match cursor {
        None => {
            // First page
            sqlx::query_as!(
                Payment,
                "SELECT * FROM payments ORDER BY created_at DESC, id DESC LIMIT 50"
            )
            .fetch_all(pool)
            .await
            .unwrap()
        }
        Some((last_created_at, last_id)) => {
            // Subsequent pages — use cursor
            sqlx::query_as!(
                Payment,
                r#"
                SELECT * FROM payments
                WHERE (created_at, id) < ($1, $2)
                ORDER BY created_at DESC, id DESC
                LIMIT 50
                "#,
                last_created_at,
                last_id
            )
            .fetch_all(pool)
            .await
            .unwrap()
        }
    }
}
```

### Connection Pool Tuning

```rust
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

pub async fn create_optimized_pool(database_url: &str) -> PgPool {
    // Rule of thumb: max_connections = (num_cores * 2) + effective_spindle_count
    // For a 4-core machine with SSD: ~10 connections
    // For high-throughput payment service: 20-50 connections
    PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)           // Keep warm connections ready
        .acquire_timeout(Duration::from_secs(3))   // Fail fast if pool exhausted
        .idle_timeout(Duration::from_secs(600))    // Release idle connections
        .max_lifetime(Duration::from_secs(1800))   // Recycle connections every 30min
        .test_before_acquire(false)   // Skip ping — faster acquisition
        .connect(database_url)
        .await
        .expect("Failed to create pool")
}
```

---

## 4. Caching Strategies

### Redis Caching for Payment Lookups

```rust
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

pub struct PaymentCache {
    redis: redis::aio::ConnectionManager,
    ttl_seconds: u64,
}

impl PaymentCache {
    pub async fn get(&mut self, payment_id: Uuid) -> Option<Payment> {
        let key = format!("payment:{}", payment_id);
        let cached: Option<String> = self.redis.get(&key).await.ok()?;
        serde_json::from_str(&cached?).ok()
    }

    pub async fn set(&mut self, payment: &Payment) {
        let key = format!("payment:{}", payment.id);
        let value = serde_json::to_string(payment).unwrap_or_default();
        let _: () = self.redis
            .set_ex(&key, value, self.ttl_seconds)
            .await
            .unwrap_or(());
    }

    pub async fn invalidate(&mut self, payment_id: Uuid) {
        let key = format!("payment:{}", payment_id);
        let _: () = self.redis.del(&key).await.unwrap_or(());
    }
}

// Cache-aside pattern
pub async fn get_payment_cached(
    pool: &PgPool,
    cache: &mut PaymentCache,
    id: Uuid,
) -> Result<Payment, PaymentError> {
    // 1. Check cache
    if let Some(cached) = cache.get(id).await {
        return Ok(cached);
    }

    // 2. Cache miss — fetch from DB
    let payment = sqlx::query_as!(Payment, "SELECT * FROM payments WHERE id = $1", id)
        .fetch_optional(pool)
        .await?
        .ok_or(PaymentError::NotFound(id))?;

    // 3. Populate cache
    cache.set(&payment).await;

    Ok(payment)
}

// Cache invalidation on update
pub async fn update_payment_status_cached(
    pool: &PgPool,
    cache: &mut PaymentCache,
    id: Uuid,
    status: &str,
) -> Result<Payment, PaymentError> {
    let updated = sqlx::query_as!(
        Payment,
        "UPDATE payments SET status = $2, updated_at = NOW() WHERE id = $1 RETURNING *",
        id, status
    )
    .fetch_one(pool)
    .await?;

    // Invalidate stale cache entry
    cache.invalidate(id).await;

    Ok(updated)
}
```

---

## 5. Async Concurrency — Processing in Parallel

```rust
use futures::future::join_all;
use tokio::task::JoinSet;

// Process multiple payments concurrently
pub async fn process_batch(
    pool: &PgPool,
    payment_ids: Vec<Uuid>,
) -> Vec<Result<Payment, PaymentError>> {
    // Spawn all tasks concurrently
    let futures: Vec<_> = payment_ids
        .into_iter()
        .map(|id| {
            let pool = pool.clone();
            async move { process_single_payment(&pool, id).await }
        })
        .collect();

    // Wait for all to complete
    join_all(futures).await
}

// Bounded concurrency — don't overwhelm the gateway
pub async fn process_batch_bounded(
    pool: &PgPool,
    payment_ids: Vec<Uuid>,
    concurrency: usize,
) -> Vec<Result<Payment, PaymentError>> {
    use futures::stream::{self, StreamExt};

    stream::iter(payment_ids)
        .map(|id| {
            let pool = pool.clone();
            async move { process_single_payment(&pool, id).await }
        })
        .buffer_unordered(concurrency) // Max N concurrent at a time
        .collect()
        .await
}

// JoinSet for structured concurrency with cancellation
pub async fn process_with_timeout(
    pool: &PgPool,
    payment_ids: Vec<Uuid>,
) -> Vec<Result<Payment, PaymentError>> {
    let mut set = JoinSet::new();

    for id in payment_ids {
        let pool = pool.clone();
        set.spawn(async move {
            tokio::time::timeout(
                std::time::Duration::from_secs(5),
                process_single_payment(&pool, id),
            )
            .await
            .unwrap_or(Err(PaymentError::Timeout(id)))
        });
    }

    let mut results = vec![];
    while let Some(result) = set.join_next().await {
        results.push(result.unwrap_or(Err(PaymentError::TaskPanicked)));
    }
    results
}
```

---

## 6. Reducing Allocations

Allocations are expensive in hot paths. Rust gives you tools to minimize them.

```rust
// BAD: Allocates a new String on every call
fn get_status_label(status: &str) -> String {
    match status {
        "pending" => "Pending".to_string(),
        "succeeded" => "Succeeded".to_string(),
        "failed" => "Failed".to_string(),
        _ => "Unknown".to_string(),
    }
}

// GOOD: Returns &'static str — zero allocation
fn get_status_label(status: &str) -> &'static str {
    match status {
        "pending" => "Pending",
        "succeeded" => "Succeeded",
        "failed" => "Failed",
        _ => "Unknown",
    }
}

// BAD: Clones the entire payment for every log call
fn log_payment(payment: Payment) {
    tracing::info!("Payment: {:?}", payment);
}

// GOOD: Borrow — no clone
fn log_payment(payment: &Payment) {
    tracing::info!(
        payment_id = %payment.id,
        amount = payment.amount,
        status = %payment.status,
        "Payment processed"
    );
}

// BAD: Vec allocation for small fixed sets
fn supported_currencies() -> Vec<&'static str> {
    vec!["USD", "EUR", "GBP"]
}

// GOOD: Static array — stack allocated
const SUPPORTED_CURRENCIES: &[&str] = &["USD", "EUR", "GBP", "SGD", "AUD"];

fn is_supported(currency: &str) -> bool {
    SUPPORTED_CURRENCIES.contains(&currency)
}
```

---

## 7. Monitoring Latency in Production

```rust
use std::time::Instant;
use tracing::instrument;

// Track p50, p95, p99 latency for payment operations
#[instrument(skip(pool))]
pub async fn process_payment_with_metrics(
    pool: &PgPool,
    payment_id: Uuid,
) -> Result<Payment, PaymentError> {
    let start = Instant::now();

    let result = process_payment(pool, payment_id).await;

    let duration = start.elapsed();

    // Record to Prometheus histogram
    PAYMENT_LATENCY.observe(duration.as_secs_f64());

    // Log slow payments (> 1 second)
    if duration.as_millis() > 1000 {
        tracing::warn!(
            payment_id = %payment_id,
            duration_ms = duration.as_millis(),
            "Slow payment processing detected"
        );
    }

    result
}
```

---

## Performance Targets for Payment Systems

| Operation | Target p50 | Target p99 | Alert Threshold |
|-----------|-----------|-----------|-----------------|
| Payment create (DB write) | < 10ms | < 50ms | > 200ms |
| Payment lookup (DB read) | < 5ms | < 20ms | > 100ms |
| Payment lookup (cache hit) | < 1ms | < 5ms | > 20ms |
| Gateway charge | < 200ms | < 1000ms | > 3000ms |
| Kafka publish | < 5ms | < 50ms | > 200ms |
| Full payment flow | < 300ms | < 1500ms | > 5000ms |

---

## Exercises

### Exercise 1: Benchmark Comparison
Write benchmarks comparing:
- `HashMap` vs `BTreeMap` for a currency lookup table
- `String::from()` vs `to_string()` vs `format!()` for building payment IDs
- Offset pagination vs keyset pagination at page 1, 100, 1000

### Exercise 2: Fix the N+1
Given a function that loads parking sessions and their associated payments separately, rewrite it as a single JOIN query and benchmark the improvement.

### Exercise 3: Bounded Concurrency
Implement a batch payment processor that:
- Processes up to 1000 payments
- Limits concurrency to 10 at a time (don't overwhelm the gateway)
- Collects all results (success and failure)
- Reports total time and per-payment latency

---

## Key Takeaways

1. **Measure first** — use Criterion before optimizing anything
2. **Flamegraph** — find the actual bottleneck, don't guess
3. **Keyset pagination** — OFFSET is O(n), keyset is O(log n)
4. **JOIN over N+1** — one query beats N queries every time
5. **Pool tuning** — min_connections keeps warm connections ready
6. **Cache-aside** — cache reads, invalidate on writes
7. **`buffer_unordered`** — bounded concurrency for batch processing
8. **Avoid clones in hot paths** — borrow instead, return `&'static str` for labels
