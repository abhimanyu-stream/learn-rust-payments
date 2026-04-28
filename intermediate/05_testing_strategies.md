# Testing Strategies for Payment Systems in Rust

## Overview
Payment systems require rigorous testing. A bug that processes a payment twice or fails to record a refund has real financial consequences. This module covers unit tests, integration tests, property-based tests, and mocking strategies.

---

## Setup

```toml
[dev-dependencies]
tokio-test = "0.4"
mockall = "0.12"
proptest = "1"
fake = { version = "2", features = ["derive"] }
wiremock = "0.6"
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "migrate"] }
```

---

## Unit Tests

Unit tests verify individual functions in isolation. Keep them fast — no database, no network.

```rust
// src/domain/payment.rs

use crate::errors::PaymentError;
use uuid::Uuid;

pub fn validate_amount(amount: i64) -> Result<(), PaymentError> {
    if amount <= 0 {
        return Err(PaymentError::ValidationError(
            format!("Amount must be positive, got {}", amount)
        ));
    }
    if amount > 999_999_99 { // $999,999.99 max
        return Err(PaymentError::ValidationError(
            "Amount exceeds maximum allowed".to_string()
        ));
    }
    Ok(())
}

pub fn validate_currency(currency: &str) -> Result<(), PaymentError> {
    const SUPPORTED: &[&str] = &["USD", "EUR", "GBP", "SGD", "AUD"];
    if !SUPPORTED.contains(&currency) {
        return Err(PaymentError::ValidationError(
            format!("Currency '{}' is not supported", currency)
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Amount validation ---

    #[test]
    fn test_valid_amount() {
        assert!(validate_amount(100).is_ok());
        assert!(validate_amount(1).is_ok());
        assert!(validate_amount(99_999_999).is_ok());
    }

    #[test]
    fn test_zero_amount_is_invalid() {
        let err = validate_amount(0).unwrap_err();
        assert!(err.to_string().contains("positive"));
    }

    #[test]
    fn test_negative_amount_is_invalid() {
        assert!(validate_amount(-1).is_err());
        assert!(validate_amount(-1000).is_err());
    }

    #[test]
    fn test_amount_exceeds_maximum() {
        assert!(validate_amount(1_000_000_00).is_err());
    }

    // --- Currency validation ---

    #[test]
    fn test_supported_currencies() {
        for currency in &["USD", "EUR", "GBP"] {
            assert!(validate_currency(currency).is_ok(), "{} should be valid", currency);
        }
    }

    #[test]
    fn test_unsupported_currency() {
        assert!(validate_currency("XYZ").is_err());
        assert!(validate_currency("usd").is_err()); // case-sensitive
        assert!(validate_currency("").is_err());
    }
}
```

---

## Integration Tests with a Real Database

SQLx provides `#[sqlx::test]` which spins up a fresh database for each test.

```rust
// tests/payment_repository_test.rs

use sqlx::PgPool;
use uuid::Uuid;
use your_crate::{
    repository::PaymentRepository,
    models::CreatePaymentDto,
};

#[sqlx::test(migrations = "./migrations")]
async fn test_create_and_fetch_payment(pool: PgPool) {
    let repo = PaymentRepository::new(pool);
    let merchant_id = Uuid::new_v4();

    let dto = CreatePaymentDto {
        merchant_id,
        amount: 2500,
        currency: "USD".to_string(),
        payment_method: Some("card".to_string()),
        description: Some("Coffee".to_string()),
        idempotency_key: Some("key-001".to_string()),
    };

    // Create
    let created = repo.create(&dto).await.unwrap();
    assert_eq!(created.amount, 2500);
    assert_eq!(created.status, "pending");

    // Fetch
    let fetched = repo.find_by_id(created.id).await.unwrap().unwrap();
    assert_eq!(fetched.id, created.id);
    assert_eq!(fetched.currency, "USD");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_idempotency_returns_same_payment(pool: PgPool) {
    let repo = PaymentRepository::new(pool.clone());
    let merchant_id = Uuid::new_v4();

    let dto = CreatePaymentDto {
        merchant_id,
        amount: 1000,
        currency: "EUR".to_string(),
        payment_method: None,
        description: None,
        idempotency_key: Some("idem-abc".to_string()),
    };

    let first = repo.create(&dto).await.unwrap();
    // Second call with same idempotency key should return the same payment
    let second = repo.find_by_idempotency_key("idem-abc").await.unwrap().unwrap();

    assert_eq!(first.id, second.id);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_refund_exceeding_amount_fails(pool: PgPool) {
    // Setup: create and succeed a payment
    let payment_id = create_succeeded_payment(&pool, 5000).await;

    // Attempt to refund more than the payment amount
    let result = process_refund(&pool, payment_id, 6000, None).await;

    assert!(result.is_err());
}
```

---

## Mocking with `mockall`

Mock external dependencies (gateways, third-party APIs) to test business logic in isolation.

```rust
use mockall::{automock, predicate::*};
use async_trait::async_trait;

// Define a trait for the payment gateway
#[automock]
#[async_trait]
pub trait PaymentGateway: Send + Sync {
    async fn charge(
        &self,
        amount: i64,
        currency: &str,
        card_token: &str,
    ) -> Result<String, GatewayError>; // Returns gateway transaction ID

    async fn refund(
        &self,
        gateway_id: &str,
        amount: i64,
    ) -> Result<String, GatewayError>;
}

// Business logic that depends on the gateway trait
pub struct PaymentService<G: PaymentGateway> {
    gateway: G,
    pool: PgPool,
}

impl<G: PaymentGateway> PaymentService<G> {
    pub async fn process_payment(
        &self,
        payment_id: Uuid,
        card_token: &str,
    ) -> Result<Payment, PaymentError> {
        let payment = get_payment(&self.pool, payment_id).await?;

        let gateway_id = self.gateway
            .charge(payment.amount, &payment.currency, card_token)
            .await
            .map_err(PaymentError::GatewayError)?;

        update_status(&self.pool, payment_id, "succeeded", Some(&gateway_id)).await
    }
}

// Tests using the mock
#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::*;

    #[tokio::test]
    async fn test_successful_payment_processing() {
        let mut mock_gateway = MockPaymentGateway::new();

        // Set expectation: charge will be called once and return a gateway ID
        mock_gateway
            .expect_charge()
            .with(eq(5000), eq("USD"), eq("tok_test"))
            .times(1)
            .returning(|_, _, _| Ok("gw_txn_123".to_string()));

        // ... test the service with the mock
    }

    #[tokio::test]
    async fn test_payment_declined_by_gateway() {
        let mut mock_gateway = MockPaymentGateway::new();

        mock_gateway
            .expect_charge()
            .times(1)
            .returning(|_, _, _| Err(GatewayError::Declined {
                gateway: "stripe".to_string(),
                reason: "insufficient_funds".to_string(),
            }));

        // Verify the service handles decline correctly
    }
}
```

---

## Mocking HTTP with `wiremock`

Test code that calls external payment gateway APIs:

```rust
use wiremock::{MockServer, Mock, ResponseTemplate};
use wiremock::matchers::{method, path, header};

#[tokio::test]
async fn test_stripe_charge_success() {
    // Start a mock HTTP server
    let mock_server = MockServer::start().await;

    // Register expected request and response
    Mock::given(method("POST"))
        .and(path("/v1/charges"))
        .and(header("Authorization", "Bearer sk_test_123"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({
                    "id": "ch_test_abc",
                    "status": "succeeded",
                    "amount": 5000,
                    "currency": "usd"
                }))
        )
        .mount(&mock_server)
        .await;

    // Point your HTTP client at the mock server
    let client = StripeClient::new(
        "sk_test_123",
        &mock_server.uri(), // Use mock server URL instead of real Stripe
    );

    let result = client.charge(5000, "usd", "tok_visa").await.unwrap();
    assert_eq!(result.id, "ch_test_abc");
    assert_eq!(result.status, "succeeded");
}

#[tokio::test]
async fn test_stripe_charge_declined() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/charges"))
        .respond_with(
            ResponseTemplate::new(402)
                .set_body_json(serde_json::json!({
                    "error": {
                        "code": "card_declined",
                        "message": "Your card was declined."
                    }
                }))
        )
        .mount(&mock_server)
        .await;

    let client = StripeClient::new("sk_test_123", &mock_server.uri());
    let result = client.charge(5000, "usd", "tok_declined").await;

    assert!(result.is_err());
}
```

---

## Property-Based Testing with `proptest`

Property-based tests generate hundreds of random inputs to find edge cases you wouldn't think of.

```rust
use proptest::prelude::*;

// Define strategies for generating valid payment data
fn valid_amount() -> impl Strategy<Value = i64> {
    1i64..=99_999_999i64
}

fn valid_currency() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("USD".to_string()),
        Just("EUR".to_string()),
        Just("GBP".to_string()),
    ]
}

proptest! {
    // Property: any valid amount should pass validation
    #[test]
    fn valid_amounts_always_pass(amount in valid_amount()) {
        prop_assert!(validate_amount(amount).is_ok());
    }

    // Property: zero and negative amounts always fail
    #[test]
    fn non_positive_amounts_always_fail(amount in i64::MIN..=0i64) {
        prop_assert!(validate_amount(amount).is_err());
    }

    // Property: converting amount to display and back is lossless
    #[test]
    fn amount_display_roundtrip(amount in valid_amount()) {
        let display = format_amount(amount, "USD"); // e.g., "$50.00"
        let parsed = parse_amount_display(&display).unwrap();
        prop_assert_eq!(amount, parsed);
    }

    // Property: idempotent operations return the same result
    #[test]
    fn idempotency_key_always_returns_same_payment(
        amount in valid_amount(),
        currency in valid_currency(),
    ) {
        // This would be an async test in practice — use tokio::test + proptest together
        let key = format!("idem-{}-{}", amount, currency);
        // First and second calls with same key return same payment ID
    }
}

// Monetary arithmetic properties
proptest! {
    // Property: splitting a payment and summing parts equals original
    #[test]
    fn payment_split_sums_to_original(
        total in 2i64..=100_000i64,
        split_ratio in 1u8..=99u8,
    ) {
        let part1 = (total * split_ratio as i64) / 100;
        let part2 = total - part1;
        prop_assert_eq!(part1 + part2, total);
    }

    // Property: refund cannot exceed payment amount
    #[test]
    fn refund_never_exceeds_payment(
        payment_amount in valid_amount(),
        refund_amount in valid_amount(),
    ) {
        if refund_amount > payment_amount {
            // Should always return an error
            let result = validate_refund_amount(refund_amount, payment_amount);
            prop_assert!(result.is_err());
        }
    }
}
```

---

## Test Organization

```
src/
  domain/
    payment.rs          # Business logic
    payment_test.rs     # Unit tests (inline or separate)
  repository/
    payment_repo.rs
tests/
  integration/
    payment_api_test.rs # Full API integration tests
    payment_repo_test.rs
  property/
    payment_props.rs    # Property-based tests
```

---

## Exercises

### Exercise 1: Unit Test Suite
Write unit tests for:
- Amount validation (boundary values: 0, 1, max, max+1)
- Currency validation (all supported, unsupported, empty, lowercase)
- Status transition validation (all valid and invalid transitions)

### Exercise 2: Integration Test
Write an integration test that:
1. Creates a payment
2. Processes it (updates to `succeeded`)
3. Creates a partial refund
4. Verifies the refund amount is correct
5. Attempts a second refund that would exceed the original — verify it fails

### Exercise 3: Property-Based Test
Write property tests for:
- Any valid payment amount formatted as currency and parsed back equals the original
- Partial refunds always sum to ≤ original payment amount
- Idempotency key always returns the same payment regardless of how many times called

---

## Key Takeaways

1. **Unit tests** — fast, no I/O, test pure logic
2. **`#[sqlx::test]`** — isolated DB per test, no cleanup needed
3. **`mockall`** — mock traits for gateway/external dependencies
4. **`wiremock`** — mock HTTP servers for real HTTP client testing
5. **`proptest`** — find edge cases in monetary arithmetic and validation
6. **Test the unhappy path** — declined payments, duplicate keys, invalid transitions are as important as the happy path
