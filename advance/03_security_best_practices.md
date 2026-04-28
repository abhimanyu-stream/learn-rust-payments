# Security Best Practices for Payment Systems in Rust

## Overview
Payment systems are high-value targets. This module covers secure-by-design principles: input validation, encryption, secrets management, PCI-DSS awareness, webhook signature verification, and audit logging — all directly relevant to the Arrive JD's "security focus" requirement.

---

## 1. Input Validation and Sanitization

Never trust input. Validate everything at the boundary.

```rust
use validator::Validate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate)]
pub struct CreatePaymentRequest {
    #[validate(range(min = 1, max = 99_999_999, message = "Amount must be between 1 and 99,999,999 cents"))]
    pub amount: i64,

    #[validate(length(equal = 3), custom = "validate_currency")]
    pub currency: String,

    #[validate(length(min = 1, max = 64))]
    pub merchant_id: String,

    #[validate(length(max = 255))]
    pub description: Option<String>,

    // Idempotency key: alphanumeric + hyphens only, max 64 chars
    #[validate(length(max = 64), regex = "IDEMPOTENCY_KEY_REGEX")]
    pub idempotency_key: Option<String>,
}

lazy_static::lazy_static! {
    static ref IDEMPOTENCY_KEY_REGEX: regex::Regex =
        regex::Regex::new(r"^[a-zA-Z0-9\-_]+$").unwrap();
}

fn validate_currency(currency: &str) -> Result<(), validator::ValidationError> {
    const ALLOWED: &[&str] = &["USD", "EUR", "GBP", "SGD", "AUD", "CAD"];
    if ALLOWED.contains(&currency) {
        Ok(())
    } else {
        Err(validator::ValidationError::new("unsupported_currency"))
    }
}

// Validate in handler — reject before any business logic
pub async fn create_payment(
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<Json<PaymentResponse>, ApiError> {
    payload.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Safe to proceed
    Ok(Json(process_payment(payload).await?))
}
```

---

## 2. Secrets Management

Never hardcode secrets. Use environment variables or a secrets manager.

```rust
use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub stripe_secret_key: String,
    pub webhook_secret: String,
    pub jwt_secret: String,
    pub redis_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            database_url: required_env("DATABASE_URL")?,
            stripe_secret_key: required_env("STRIPE_SECRET_KEY")?,
            webhook_secret: required_env("WEBHOOK_SECRET")?,
            jwt_secret: required_env("JWT_SECRET")?,
            redis_url: required_env("REDIS_URL")?,
        })
    }
}

fn required_env(key: &str) -> Result<String, ConfigError> {
    env::var(key).map_err(|_| ConfigError::MissingEnvVar(key.to_string()))
}

// In production: use AWS Secrets Manager or HashiCorp Vault
use aws_sdk_secretsmanager::Client as SecretsClient;

pub async fn get_secret(client: &SecretsClient, secret_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let response = client
        .get_secret_value()
        .secret_id(secret_name)
        .send()
        .await?;

    Ok(response.secret_string().unwrap_or_default().to_string())
}
```

---

## 3. Webhook Signature Verification

Always verify that webhooks come from the expected source (Stripe, PayPal, etc.).

```rust
use hmac::{Hmac, Mac};
use sha2::Sha256;
use hex;

type HmacSha256 = Hmac<Sha256>;

/// Verify Stripe-style webhook signature
/// Stripe sends: Stripe-Signature: t=timestamp,v1=signature
pub fn verify_stripe_webhook(
    payload: &[u8],
    signature_header: &str,
    secret: &str,
) -> Result<(), WebhookError> {
    // Parse the signature header
    let parts: std::collections::HashMap<&str, &str> = signature_header
        .split(',')
        .filter_map(|part| {
            let mut kv = part.splitn(2, '=');
            Some((kv.next()?, kv.next()?))
        })
        .collect();

    let timestamp = parts.get("t")
        .ok_or(WebhookError::MissingTimestamp)?;

    let signature = parts.get("v1")
        .ok_or(WebhookError::MissingSignature)?;

    // Replay attack prevention: reject webhooks older than 5 minutes
    let ts: i64 = timestamp.parse().map_err(|_| WebhookError::InvalidTimestamp)?;
    let now = chrono::Utc::now().timestamp();
    if (now - ts).abs() > 300 {
        return Err(WebhookError::ReplayAttack);
    }

    // Compute expected signature
    let signed_payload = format!("{}.{}", timestamp, String::from_utf8_lossy(payload));

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| WebhookError::InvalidSecret)?;
    mac.update(signed_payload.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());

    // Constant-time comparison to prevent timing attacks
    if !constant_time_eq(signature.as_bytes(), expected.as_bytes()) {
        return Err(WebhookError::InvalidSignature);
    }

    Ok(())
}

/// Constant-time byte comparison — prevents timing side-channel attacks
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[derive(Debug, thiserror::Error)]
pub enum WebhookError {
    #[error("Missing timestamp in signature header")]
    MissingTimestamp,
    #[error("Missing signature in header")]
    MissingSignature,
    #[error("Invalid timestamp format")]
    InvalidTimestamp,
    #[error("Webhook is too old — possible replay attack")]
    ReplayAttack,
    #[error("Invalid webhook signature")]
    InvalidSignature,
    #[error("Invalid secret key")]
    InvalidSecret,
}
```

---

## 4. JWT Authentication

```rust
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use chrono::{Duration, Utc};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,          // Subject (merchant_id)
    pub exp: i64,             // Expiry timestamp
    pub iat: i64,             // Issued at
    pub scope: Vec<String>,   // Permissions: ["payments:read", "payments:write"]
}

pub fn create_token(
    merchant_id: &str,
    scope: Vec<String>,
    secret: &str,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = Utc::now();
    let claims = Claims {
        sub: merchant_id.to_string(),
        exp: (now + Duration::hours(1)).timestamp(),
        iat: now.timestamp(),
        scope,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

pub fn verify_token(token: &str, secret: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(token_data.claims)
}

// Axum extractor for authenticated requests
pub struct AuthenticatedMerchant {
    pub merchant_id: String,
    pub scope: Vec<String>,
}

#[async_trait::async_trait]
impl<S> axum::extract::FromRequestParts<S> for AuthenticatedMerchant
where
    S: Send + Sync,
{
    type Rejection = (axum::http::StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or((axum::http::StatusCode::UNAUTHORIZED, "Missing Authorization header"))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or((axum::http::StatusCode::UNAUTHORIZED, "Invalid Authorization format"))?;

        let secret = std::env::var("JWT_SECRET").unwrap_or_default();
        let claims = verify_token(token, &secret)
            .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, "Invalid token"))?;

        Ok(AuthenticatedMerchant {
            merchant_id: claims.sub,
            scope: claims.scope,
        })
    }
}

// Usage in handler
pub async fn create_payment(
    merchant: AuthenticatedMerchant,
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<Json<PaymentResponse>, ApiError> {
    // Check scope
    if !merchant.scope.contains(&"payments:write".to_string()) {
        return Err(ApiError::Forbidden("Insufficient scope".to_string()));
    }

    // merchant.merchant_id is verified — safe to use
    process_payment(&merchant.merchant_id, payload).await
}
```

---

## 5. Audit Logging

Every sensitive operation must be logged for compliance and forensics.

```rust
use serde::Serialize;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub actor_id: String,         // Who performed the action
    pub actor_type: String,       // "merchant", "admin", "system"
    pub action: String,           // "payment.created", "refund.initiated"
    pub resource_type: String,    // "payment", "refund"
    pub resource_id: String,
    pub ip_address: Option<String>,
    pub result: String,           // "success", "failure"
    pub metadata: serde_json::Value,
}

pub struct AuditLogger {
    pool: PgPool,
}

impl AuditLogger {
    pub async fn log(&self, event: AuditEvent) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO audit_log (id, timestamp, actor_id, actor_type, action, resource_type, resource_id, ip_address, result, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            event.id,
            event.timestamp,
            event.actor_id,
            event.actor_type,
            event.action,
            event.resource_type,
            event.resource_id,
            event.ip_address,
            event.result,
            event.metadata
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

// Macro for easy audit logging
macro_rules! audit {
    ($logger:expr, actor = $actor:expr, action = $action:expr, resource = $resource:expr, id = $id:expr, result = $result:expr) => {
        $logger.log(AuditEvent {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            actor_id: $actor.to_string(),
            actor_type: "merchant".to_string(),
            action: $action.to_string(),
            resource_type: $resource.to_string(),
            resource_id: $id.to_string(),
            ip_address: None,
            result: $result.to_string(),
            metadata: serde_json::json!({}),
        }).await.ok();
    };
}
```

---

## 6. Rate Limiting and DDoS Protection

```rust
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct SlidingWindowRateLimiter {
    windows: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    limit: usize,
    window: Duration,
}

impl SlidingWindowRateLimiter {
    pub fn new(limit: usize, window: Duration) -> Self {
        Self {
            windows: Arc::new(Mutex::new(HashMap::new())),
            limit,
            window,
        }
    }

    pub async fn is_allowed(&self, key: &str) -> bool {
        let mut windows = self.windows.lock().await;
        let now = Instant::now();
        let entry = windows.entry(key.to_string()).or_default();

        // Remove expired entries
        entry.retain(|&t| now.duration_since(t) < self.window);

        if entry.len() < self.limit {
            entry.push(now);
            true
        } else {
            false
        }
    }
}

// Different limits for different endpoints
// POST /payments: 100 req/min per merchant
// GET /payments: 1000 req/min per merchant
// POST /refunds: 20 req/min per merchant
```

---

## PCI-DSS Awareness

Key rules for payment systems (you won't store raw card data, but know these):

1. **Never log card numbers** — mask or tokenize before logging
2. **Never store CVV** — not even temporarily
3. **Use TLS 1.2+** for all payment data in transit
4. **Tokenize card data** — use gateway tokens (Stripe's `tok_xxx`), never raw PANs
5. **Encrypt sensitive fields** at rest (card last 4, expiry)
6. **Audit logs** — retain for minimum 1 year
7. **Least privilege** — DB users should only have the permissions they need

```rust
// Masking sensitive data in logs
pub fn mask_card_number(pan: &str) -> String {
    if pan.len() < 4 {
        return "****".to_string();
    }
    let last_four = &pan[pan.len() - 4..];
    format!("****-****-****-{}", last_four)
}

// Never log this:
// tracing::info!("Processing card: {}", card_number);

// Always log this:
// tracing::info!("Processing card: {}", mask_card_number(&card_number));
```

---

## Exercises

### Exercise 1: Webhook Verifier
Implement webhook signature verification for:
- Stripe (HMAC-SHA256 with timestamp)
- PayPal (certificate-based)
Write tests that verify both valid and tampered webhooks are handled correctly.

### Exercise 2: Secure Config
Build a `Config` struct that:
- Loads from environment variables
- Validates all required fields at startup
- Refuses to start if any secret is missing or too short (e.g., JWT secret < 32 chars)

### Exercise 3: Audit Trail
Implement an audit log that records:
- Every payment creation, capture, and refund
- The merchant who performed the action
- Success/failure result
- Query the audit log for all actions by a specific merchant in the last 24 hours

---

## Key Takeaways

1. **Validate at the boundary** — reject bad input before it reaches business logic
2. **Constant-time comparison** — always use for signature/token verification
3. **Replay attack prevention** — check timestamps on webhooks
4. **Never log secrets or card data** — mask before logging
5. **Audit everything** — compliance requires a complete trail of who did what
6. **Least privilege** — DB users, API keys, and service accounts get minimum needed permissions
7. **Secrets in env vars or vaults** — never in code or config files
