# RESTful APIs with Rust Web Frameworks

## Overview
Learn to build production-ready RESTful APIs for payment systems using Axum, a modern, ergonomic web framework built on Tokio.

## Table of Contents
1. [Web Framework Comparison](#web-framework-comparison)
2. [Building APIs with Axum](#building-apis-with-axum)
3. [Request Handling and Validation](#request-handling-and-validation)
4. [Error Handling and Responses](#error-handling-and-responses)
5. [Middleware and Authentication](#middleware-and-authentication)
6. [Database Integration](#database-integration)

---

## Web Framework Comparison

### Popular Rust Web Frameworks

| Framework | Pros | Cons | Best For |
|-----------|------|------|----------|
| **Axum** | Modern, ergonomic, Tokio-based | Newer, smaller ecosystem | New projects, microservices |
| **Actix-web** | Fast, mature, feature-rich | More complex API | High-performance APIs |
| **Rocket** | Easy to learn, great DX | Requires nightly (v0.4) | Rapid prototyping |
| **Warp** | Composable filters | Steep learning curve | Complex routing needs |

**We'll use Axum** - it's modern, well-designed, and increasingly popular for payment systems.

### Setup

```toml
[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tower = "0.4"
tower-http = { version = "0.5", features = ["trace", "cors"] }
tracing = "0.1"
tracing-subscriber = "0.3"
```

---

## Building APIs with Axum

### Hello World API

```rust
use axum::{
    routing::get,
    Router,
};

#[tokio::main]
async fn main() {
    // Build our application with a route
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check));

    // Run it
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    
    println!("Server running on http://localhost:3000");
    
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Payment API v1.0"
}

async fn health_check() -> &'static str {
    "OK"
}
```

### Payment API Structure

```rust
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Serialize, Deserialize)]
struct PaymentRequest {
    amount: u64,
    currency: String,
    merchant_id: String,
    customer_id: Option<String>,
    description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PaymentResponse {
    id: String,
    amount: u64,
    currency: String,
    status: String,
    created_at: u64,
}

#[derive(Clone)]
struct AppState {
    // Shared application state
    api_key: String,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Create shared state
    let state = Arc::new(AppState {
        api_key: String::from("sk_test_123"),
    });

    // Build routes
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/payments", post(create_payment))
        .route("/payments/:id", get(get_payment))
        .route("/payments/:id/capture", post(capture_payment))
        .route("/payments/:id/refund", post(refund_payment))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    
    println!("Payment API running on http://localhost:3000");
    
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Payment API v1.0"
}

async fn health_check() -> &'static str {
    "OK"
}

async fn create_payment(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<PaymentRequest>,
) -> Result<Json<PaymentResponse>, StatusCode> {
    // Validate request
    if payload.amount == 0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Create payment
    let payment = PaymentResponse {
        id: format!("pay_{}", uuid::Uuid::new_v4()),
        amount: payload.amount,
        currency: payload.currency,
        status: String::from("pending"),
        created_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };

    Ok(Json(payment))
}

async fn get_payment(
    Path(id): Path<String>,
) -> Result<Json<PaymentResponse>, StatusCode> {
    // In real app, fetch from database
    let payment = PaymentResponse {
        id,
        amount: 5000,
        currency: String::from("USD"),
        status: String::from("completed"),
        created_at: 1234567890,
    };

    Ok(Json(payment))
}

async fn capture_payment(
    Path(id): Path<String>,
) -> Result<Json<PaymentResponse>, StatusCode> {
    // Capture logic here
    let payment = PaymentResponse {
        id,
        amount: 5000,
        currency: String::from("USD"),
        status: String::from("captured"),
        created_at: 1234567890,
    };

    Ok(Json(payment))
}

async fn refund_payment(
    Path(id): Path<String>,
) -> Result<Json<PaymentResponse>, StatusCode> {
    // Refund logic here
    let payment = PaymentResponse {
        id,
        amount: 5000,
        currency: String::from("USD"),
        status: String::from("refunded"),
        created_at: 1234567890,
    };

    Ok(Json(payment))
}
```

---

## Request Handling and Validation

### Query Parameters

```rust
#[derive(Debug, Deserialize)]
struct ListPaymentsQuery {
    merchant_id: Option<String>,
    status: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn list_payments(
    Query(params): Query<ListPaymentsQuery>,
) -> Json<Vec<PaymentResponse>> {
    let limit = params.limit.unwrap_or(10);
    let offset = params.offset.unwrap_or(0);

    // Fetch payments with filters
    let payments = vec![]; // Fetch from database

    Json(payments)
}

// Add to router:
// .route("/payments", get(list_payments))
```

### Request Validation

```rust
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Validate)]
struct CreatePaymentRequest {
    #[validate(range(min = 1, message = "Amount must be positive"))]
    amount: u64,
    
    #[validate(length(equal = 3, message = "Currency must be 3 characters"))]
    currency: String,
    
    #[validate(length(min = 1, message = "Merchant ID is required"))]
    merchant_id: String,
    
    #[validate(email(message = "Invalid email format"))]
    customer_email: Option<String>,
}

#[derive(Debug, Serialize)]
struct ValidationErrorResponse {
    errors: Vec<String>,
}

async fn create_payment_validated(
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<Json<PaymentResponse>, (StatusCode, Json<ValidationErrorResponse>)> {
    // Validate
    if let Err(errors) = payload.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .into_iter()
            .flat_map(|(_, errors)| {
                errors.iter().map(|e| {
                    e.message.as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| "Validation error".to_string())
                })
            })
            .collect();

        return Err((
            StatusCode::BAD_REQUEST,
            Json(ValidationErrorResponse {
                errors: error_messages,
            }),
        ));
    }

    // Process payment
    let payment = PaymentResponse {
        id: format!("pay_{}", uuid::Uuid::new_v4()),
        amount: payload.amount,
        currency: payload.currency,
        status: String::from("pending"),
        created_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };

    Ok(Json(payment))
}
```

### Custom Extractors

```rust
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
};

struct ApiKey(String);

#[async_trait]
impl<S> FromRequestParts<S> for ApiKey
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let api_key = parts
            .headers
            .get("X-API-Key")
            .and_then(|value| value.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "Missing API key"))?;

        // Validate API key
        if api_key.starts_with("sk_") {
            Ok(ApiKey(api_key.to_string()))
        } else {
            Err((StatusCode::UNAUTHORIZED, "Invalid API key"))
        }
    }
}

async fn protected_endpoint(
    api_key: ApiKey,
    Json(payload): Json<PaymentRequest>,
) -> Result<Json<PaymentResponse>, StatusCode> {
    println!("Authenticated with key: {}", api_key.0);
    
    // Process payment
    Ok(Json(PaymentResponse {
        id: String::from("pay_123"),
        amount: payload.amount,
        currency: payload.currency,
        status: String::from("pending"),
        created_at: 1234567890,
    }))
}
```

---

## Error Handling and Responses

### Custom Error Type

```rust
use axum::{
    response::{IntoResponse, Response},
    http::StatusCode,
};
use std::fmt;

#[derive(Debug)]
enum ApiError {
    ValidationError(String),
    NotFound(String),
    InternalError(String),
    Unauthorized,
    PaymentFailed(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            ApiError::NotFound(msg) => write!(f, "Not found: {}", msg),
            ApiError::InternalError(msg) => write!(f, "Internal error: {}", msg),
            ApiError::Unauthorized => write!(f, "Unauthorized"),
            ApiError::PaymentFailed(msg) => write!(f, "Payment failed: {}", msg),
        }
    }
}

impl std::error::Error for ApiError {}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match self {
            ApiError::ValidationError(msg) => {
                (StatusCode::BAD_REQUEST, "validation_error", msg)
            }
            ApiError::NotFound(msg) => {
                (StatusCode::NOT_FOUND, "not_found", msg)
            }
            ApiError::InternalError(msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", msg)
            }
            ApiError::Unauthorized => {
                (StatusCode::UNAUTHORIZED, "unauthorized", "Unauthorized".to_string())
            }
            ApiError::PaymentFailed(msg) => {
                (StatusCode::PAYMENT_REQUIRED, "payment_failed", msg)
            }
        };

        let body = Json(ErrorResponse {
            error: error_type.to_string(),
            message,
        });

        (status, body).into_response()
    }
}

// Usage in handlers
async fn create_payment_with_errors(
    Json(payload): Json<PaymentRequest>,
) -> Result<Json<PaymentResponse>, ApiError> {
    if payload.amount == 0 {
        return Err(ApiError::ValidationError(
            "Amount must be positive".to_string()
        ));
    }

    if payload.currency.len() != 3 {
        return Err(ApiError::ValidationError(
            "Currency must be 3 characters".to_string()
        ));
    }

    // Process payment
    Ok(Json(PaymentResponse {
        id: format!("pay_{}", uuid::Uuid::new_v4()),
        amount: payload.amount,
        currency: payload.currency,
        status: String::from("pending"),
        created_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    }))
}
```

---

## Middleware and Authentication

### Logging Middleware

```rust
use tower_http::trace::TraceLayer;

let app = Router::new()
    .route("/payments", post(create_payment))
    .layer(TraceLayer::new_for_http());
```

### CORS Middleware

```rust
use tower_http::cors::{CorsLayer, Any};

let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods(Any)
    .allow_headers(Any);

let app = Router::new()
    .route("/payments", post(create_payment))
    .layer(cors);
```

### Custom Authentication Middleware

```rust
use axum::middleware::{self, Next};
use axum::http::Request;

async fn auth_middleware<B>(
    req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|value| value.to_str().ok());

    match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            // Validate token
            Ok(next.run(req).await)
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

let protected_routes = Router::new()
    .route("/payments", post(create_payment))
    .route_layer(middleware::from_fn(auth_middleware));

let app = Router::new()
    .route("/health", get(health_check))
    .merge(protected_routes);
```

### Rate Limiting Middleware

```rust
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct RateLimiter {
    requests: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    max_requests: usize,
    window: Duration,
}

impl RateLimiter {
    fn new(max_requests: usize, window: Duration) -> Self {
        RateLimiter {
            requests: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window,
        }
    }

    async fn check(&self, key: String) -> bool {
        let mut requests = self.requests.lock().await;
        let now = Instant::now();

        let entry = requests.entry(key).or_insert_with(Vec::new);
        entry.retain(|&time| now.duration_since(time) < self.window);

        if entry.len() < self.max_requests {
            entry.push(now);
            true
        } else {
            false
        }
    }
}

async fn rate_limit_middleware<B>(
    State(limiter): State<RateLimiter>,
    req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {
    // Use IP or API key as rate limit key
    let key = req
        .headers()
        .get("X-API-Key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default")
        .to_string();

    if limiter.check(key).await {
        Ok(next.run(req).await)
    } else {
        Err(StatusCode::TOO_MANY_REQUESTS)
    }
}
```

---

## Database Integration

### Using SQLx with Axum

```rust
use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Clone)]
struct AppState {
    db: PgPool,
}

#[tokio::main]
async fn main() {
    // Create database pool
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://user:pass@localhost/payments".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    let state = AppState { db: pool };

    let app = Router::new()
        .route("/payments", post(create_payment_db))
        .route("/payments/:id", get(get_payment_db))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    
    axum::serve(listener, app).await.unwrap();
}

async fn create_payment_db(
    State(state): State<AppState>,
    Json(payload): Json<PaymentRequest>,
) -> Result<Json<PaymentResponse>, ApiError> {
    let id = uuid::Uuid::new_v4().to_string();
    let created_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    sqlx::query!(
        r#"
        INSERT INTO payments (id, amount, currency, merchant_id, status, created_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        id,
        payload.amount as i64,
        payload.currency,
        payload.merchant_id,
        "pending",
        created_at
    )
    .execute(&state.db)
    .await
    .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(PaymentResponse {
        id,
        amount: payload.amount,
        currency: payload.currency,
        status: String::from("pending"),
        created_at: created_at as u64,
    }))
}

async fn get_payment_db(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PaymentResponse>, ApiError> {
    let payment = sqlx::query!(
        r#"
        SELECT id, amount, currency, status, created_at
        FROM payments
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|e| ApiError::InternalError(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("Payment {} not found", id)))?;

    Ok(Json(PaymentResponse {
        id: payment.id,
        amount: payment.amount as u64,
        currency: payment.currency,
        status: payment.status,
        created_at: payment.created_at as u64,
    }))
}
```

---

## Exercises

### Exercise 1: Complete Payment API
Build a complete payment API with:
- Create, retrieve, list, capture, refund endpoints
- Request validation
- Custom error handling
- Authentication middleware
- Rate limiting

### Exercise 2: Webhook System
Implement a webhook delivery system:
- Register webhook endpoints
- Deliver payment events
- Retry failed deliveries
- Verify webhook signatures

### Exercise 3: Multi-Gateway Router
Create a payment router:
- Route payments to different gateways based on rules
- Implement failover logic
- Track gateway health
- Return unified response format

### Exercise 4: Payment Dashboard API
Build a dashboard API with:
- Transaction statistics
- Revenue reports
- Merchant analytics
- Real-time payment status

---

## Key Takeaways

1. **Axum is modern and ergonomic** - Great for new payment APIs
2. **Type-safe extractors** - Leverage Rust's type system
3. **Middleware for cross-cutting concerns** - Auth, logging, rate limiting
4. **Custom error types** - Provide clear error responses
5. **Database integration** - Use SQLx for type-safe queries
6. **Validation is critical** - Validate all payment inputs

---

## Next Steps

1. Add OpenAPI/Swagger documentation
2. Implement idempotency for payment operations
3. Add comprehensive testing (unit, integration)
4. Deploy with Docker and Kubernetes
5. Add monitoring and observability

RESTful APIs are the foundation of payment systems. Master these patterns to build robust, scalable payment infrastructure.
