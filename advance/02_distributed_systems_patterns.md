# Distributed Systems Patterns for Payment Services

## Overview
Payment systems are distributed by nature — multiple services, databases, and external gateways. This module covers the patterns that make distributed payment systems reliable: idempotency, circuit breakers, distributed tracing, and saga orchestration.

---

## 1. Idempotency at Scale

Idempotency is the most critical property in payment systems. The same request processed twice must produce the same result, not charge the customer twice.

```rust
use std::time::Duration;
use redis::AsyncCommands;
use uuid::Uuid;

pub struct IdempotencyStore {
    redis: redis::aio::ConnectionManager,
    ttl: Duration,
}

impl IdempotencyStore {
    pub fn new(redis: redis::aio::ConnectionManager) -> Self {
        Self {
            redis,
            ttl: Duration::from_secs(86400), // 24 hours
        }
    }

    // Try to acquire a lock for this idempotency key
    // Returns None if key already exists (duplicate request)
    pub async fn try_acquire(
        &mut self,
        key: &str,
    ) -> Result<Option<String>, redis::RedisError> {
        // SET key placeholder NX EX 86400
        // NX = only set if not exists
        let result: Option<String> = self.redis
            .set_options(
                format!("idem:{}", key),
                "processing",
                redis::SetOptions::default()
                    .conditional_set(redis::ExistenceCheck::NX)
                    .with_expiration(redis::SetExpiry::EX(self.ttl.as_secs())),
            )
            .await?;

        Ok(result) // Some("OK") = acquired, None = already exists
    }

    // Store the final result so duplicate requests get the same response
    pub async fn store_result(
        &mut self,
        key: &str,
        result: &str,
    ) -> Result<(), redis::RedisError> {
        self.redis
            .set_ex(
                format!("idem:{}", key),
                result,
                self.ttl.as_secs(),
            )
            .await
    }

    pub async fn get_result(
        &mut self,
        key: &str,
    ) -> Result<Option<String>, redis::RedisError> {
        self.redis.get(format!("idem:{}", key)).await
    }
}

// Middleware that handles idempotency for all payment endpoints
pub async fn idempotency_middleware(
    idempotency_key: Option<String>,
    store: &mut IdempotencyStore,
    handler: impl AsyncFn() -> Result<PaymentResponse, PaymentError>,
) -> Result<PaymentResponse, PaymentError> {
    let key = match idempotency_key {
        Some(k) => k,
        None => return handler().await, // No key = not idempotent
    };

    // Check for existing result
    if let Some(cached) = store.get_result(&key).await.ok().flatten() {
        if cached != "processing" {
            let response: PaymentResponse = serde_json::from_str(&cached)
                .map_err(|_| PaymentError::InternalError("Cache deserialization failed".into()))?;
            return Ok(response);
        }
        // Still processing — return 409 Conflict
        return Err(PaymentError::DuplicateIdempotencyKey(key));
    }

    // Acquire lock
    store.try_acquire(&key).await
        .map_err(|_| PaymentError::InternalError("Cache error".into()))?;

    // Execute handler
    let result = handler().await;

    // Store result
    if let Ok(ref response) = result {
        let serialized = serde_json::to_string(response).unwrap_or_default();
        store.store_result(&key, &serialized).await.ok();
    }

    result
}
```

---

## 2. Circuit Breaker

Prevent cascading failures when a payment gateway is down. Stop sending requests to a failing gateway and fail fast.

```rust
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq)]
pub enum CircuitState {
    Closed,           // Normal operation
    Open,             // Failing — reject requests immediately
    HalfOpen,         // Testing if service recovered
}

pub struct CircuitBreaker {
    state: Arc<Mutex<CircuitBreakerState>>,
}

struct CircuitBreakerState {
    state: CircuitState,
    failure_count: u32,
    failure_threshold: u32,   // Open after this many failures
    success_threshold: u32,   // Close after this many successes in HalfOpen
    timeout: Duration,        // How long to stay Open before trying HalfOpen
    last_failure: Option<Instant>,
    half_open_successes: u32,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, timeout: Duration) -> Self {
        Self {
            state: Arc::new(Mutex::new(CircuitBreakerState {
                state: CircuitState::Closed,
                failure_count: 0,
                failure_threshold,
                success_threshold: 2,
                timeout,
                last_failure: None,
                half_open_successes: 0,
            })),
        }
    }

    pub async fn call<F, Fut, T, E>(
        &self,
        operation: F,
    ) -> Result<T, CircuitBreakerError<E>>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T, E>>,
    {
        let mut state = self.state.lock().await;

        match state.state {
            CircuitState::Open => {
                // Check if timeout has elapsed
                if let Some(last_failure) = state.last_failure {
                    if last_failure.elapsed() >= state.timeout {
                        state.state = CircuitState::HalfOpen;
                        state.half_open_successes = 0;
                        tracing::info!("Circuit breaker: Open → HalfOpen");
                    } else {
                        return Err(CircuitBreakerError::Open);
                    }
                }
            }
            _ => {}
        }

        drop(state); // Release lock before calling operation

        let result = operation().await;

        let mut state = self.state.lock().await;
        match &result {
            Ok(_) => {
                match state.state {
                    CircuitState::HalfOpen => {
                        state.half_open_successes += 1;
                        if state.half_open_successes >= state.success_threshold {
                            state.state = CircuitState::Closed;
                            state.failure_count = 0;
                            tracing::info!("Circuit breaker: HalfOpen → Closed");
                        }
                    }
                    CircuitState::Closed => {
                        state.failure_count = 0; // Reset on success
                    }
                    _ => {}
                }
            }
            Err(_) => {
                state.failure_count += 1;
                state.last_failure = Some(Instant::now());

                if state.failure_count >= state.failure_threshold
                    || state.state == CircuitState::HalfOpen
                {
                    state.state = CircuitState::Open;
                    tracing::warn!(
                        failures = state.failure_count,
                        "Circuit breaker: → Open"
                    );
                }
            }
        }

        result.map_err(CircuitBreakerError::Inner)
    }
}

#[derive(Debug)]
pub enum CircuitBreakerError<E> {
    Open,       // Circuit is open — request rejected
    Inner(E),   // Underlying error
}

// Usage with payment gateway
pub struct GatewayWithCircuitBreaker {
    gateway: StripeGateway,
    circuit_breaker: CircuitBreaker,
}

impl GatewayWithCircuitBreaker {
    pub async fn charge(&self, amount: i64, currency: &str) -> Result<String, PaymentError> {
        self.circuit_breaker
            .call(|| self.gateway.charge(amount, currency))
            .await
            .map_err(|e| match e {
                CircuitBreakerError::Open => PaymentError::GatewayError(
                    GatewayError::Unavailable("stripe".to_string())
                ),
                CircuitBreakerError::Inner(e) => e,
            })
    }
}
```

---

## 3. Saga Pattern — Distributed Transactions

When a payment involves multiple services (payment, inventory, shipping), use the Saga pattern to coordinate and compensate on failure.

```rust
use async_trait::async_trait;

// Each step in the saga has a forward action and a compensating action
#[async_trait]
pub trait SagaStep: Send + Sync {
    type Output: Send;
    type Error: Send + std::fmt::Debug;

    async fn execute(&self) -> Result<Self::Output, Self::Error>;
    async fn compensate(&self) -> Result<(), Self::Error>;
    fn name(&self) -> &str;
}

// Parking payment saga: Reserve spot → Charge payment → Confirm reservation
pub struct ParkingPaymentSaga {
    steps: Vec<Box<dyn SagaStep<Output = (), Error = Box<dyn std::error::Error + Send>>>>,
    completed: Vec<usize>,
}

impl ParkingPaymentSaga {
    pub async fn execute(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        for (i, step) in self.steps.iter().enumerate() {
            tracing::info!("Executing saga step: {}", step.name());

            match step.execute().await {
                Ok(_) => {
                    self.completed.push(i);
                }
                Err(e) => {
                    tracing::error!("Saga step '{}' failed: {:?}", step.name(), e);
                    self.compensate().await;
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    async fn compensate(&self) {
        // Compensate in reverse order
        for &i in self.completed.iter().rev() {
            let step = &self.steps[i];
            tracing::info!("Compensating saga step: {}", step.name());
            if let Err(e) = step.compensate().await {
                tracing::error!("Compensation failed for '{}': {:?}", step.name(), e);
                // In production: alert ops team, manual intervention needed
            }
        }
    }
}

// Concrete steps
pub struct ReserveParkingSpotStep {
    spot_id: Uuid,
    session_id: Uuid,
    parking_service: Arc<ParkingService>,
}

#[async_trait]
impl SagaStep for ReserveParkingSpotStep {
    type Output = ();
    type Error = Box<dyn std::error::Error + Send>;

    async fn execute(&self) -> Result<(), Self::Error> {
        self.parking_service.reserve_spot(self.spot_id, self.session_id).await?;
        Ok(())
    }

    async fn compensate(&self) -> Result<(), Self::Error> {
        self.parking_service.release_spot(self.spot_id, self.session_id).await?;
        Ok(())
    }

    fn name(&self) -> &str { "reserve_parking_spot" }
}
```

---

## 4. Distributed Tracing with OpenTelemetry

```toml
[dependencies]
opentelemetry = "0.22"
opentelemetry-otlp = { version = "0.15", features = ["grpc-tonic"] }
tracing-opentelemetry = "0.23"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

```rust
use opentelemetry::global;
use opentelemetry_otlp::WithExportConfig;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_tracing(service_name: &str, otlp_endpoint: &str) {
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(otlp_endpoint),
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)
        .expect("Failed to initialize tracer");

    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .with(telemetry)
        .init();
}

// Instrument payment processing with spans
#[tracing::instrument(
    skip(pool, gateway),
    fields(
        payment_id = %payment_id,
        merchant_id = %merchant_id,
        amount = amount,
        currency = %currency,
    )
)]
pub async fn process_payment(
    pool: &PgPool,
    gateway: &dyn PaymentGateway,
    payment_id: Uuid,
    merchant_id: Uuid,
    amount: i64,
    currency: &str,
) -> Result<Payment, PaymentError> {
    tracing::info!("Starting payment processing");

    let payment = {
        let _span = tracing::info_span!("db.fetch_payment").entered();
        get_payment(pool, payment_id).await?
    };

    let gateway_id = {
        let _span = tracing::info_span!("gateway.charge",
            gateway = "stripe",
            amount = amount,
        ).entered();
        gateway.charge(amount, currency, "tok_test").await
            .map_err(PaymentError::GatewayError)?
    };

    tracing::info!(gateway_id = %gateway_id, "Payment succeeded");

    let updated = {
        let _span = tracing::info_span!("db.update_status").entered();
        update_status(pool, payment_id, "succeeded", Some(&gateway_id)).await?
    };

    Ok(updated)
}
```

---

## 5. Health Checks and Readiness Probes

```rust
use axum::{Json, http::StatusCode};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthStatus {
    pub status: String,
    pub checks: Vec<ComponentHealth>,
}

#[derive(Serialize)]
pub struct ComponentHealth {
    pub name: String,
    pub status: String,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

pub async fn health_check(
    State(state): State<Arc<AppState>>,
) -> (StatusCode, Json<HealthStatus>) {
    let mut checks = vec![];
    let mut all_healthy = true;

    // Check database
    let db_start = Instant::now();
    let db_health = match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => ComponentHealth {
            name: "database".to_string(),
            status: "healthy".to_string(),
            latency_ms: Some(db_start.elapsed().as_millis() as u64),
            error: None,
        },
        Err(e) => {
            all_healthy = false;
            ComponentHealth {
                name: "database".to_string(),
                status: "unhealthy".to_string(),
                latency_ms: None,
                error: Some(e.to_string()),
            }
        }
    };
    checks.push(db_health);

    // Check Kafka
    let kafka_health = match state.kafka_producer.ping().await {
        Ok(latency) => ComponentHealth {
            name: "kafka".to_string(),
            status: "healthy".to_string(),
            latency_ms: Some(latency),
            error: None,
        },
        Err(e) => {
            all_healthy = false;
            ComponentHealth {
                name: "kafka".to_string(),
                status: "unhealthy".to_string(),
                latency_ms: None,
                error: Some(e.to_string()),
            }
        }
    };
    checks.push(kafka_health);

    let status = if all_healthy {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (status, Json(HealthStatus {
        status: if all_healthy { "healthy".to_string() } else { "unhealthy".to_string() },
        checks,
    }))
}
```

---

## Exercises

### Exercise 1: Circuit Breaker with Fallback
Implement a circuit breaker that:
- Falls back to a secondary gateway when primary is open
- Logs all state transitions
- Exposes circuit state via a `/circuit-status` endpoint

### Exercise 2: Distributed Saga
Implement a parking payment saga with 3 steps:
1. Reserve parking spot
2. Charge payment
3. Send confirmation email
Each step must have a compensating action.

### Exercise 3: Tracing
Add OpenTelemetry tracing to a payment API:
- Trace spans for DB queries, gateway calls, and Kafka publishes
- Add custom attributes (payment_id, merchant_id, amount)
- Verify traces appear in Jaeger UI

---

## Key Takeaways

1. **Idempotency** — use Redis with NX flag to prevent duplicate processing
2. **Circuit breaker** — fail fast when a gateway is down, try recovery after timeout
3. **Saga pattern** — coordinate multi-service operations with compensating transactions
4. **Distributed tracing** — instrument every I/O operation with spans
5. **Health checks** — expose `/health` and `/ready` for Kubernetes probes
6. **Outbox pattern** — guarantee event delivery even on service crash
