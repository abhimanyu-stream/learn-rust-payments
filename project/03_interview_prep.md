# Interview Preparation — Senior Rust Engineer, Payment Domain

## Overview
This guide prepares you for the Arrive Senior Software Engineer interview. It covers Rust technical questions, payment domain knowledge, system design, and behavioral questions aligned to the JD.

---

## Part 1: Rust Technical Questions

### Ownership and Borrowing

**Q: Explain Rust's ownership model. Why does it matter for payment systems?**

A: Rust's ownership model ensures each value has exactly one owner. When the owner goes out of scope, the value is dropped. This eliminates use-after-free bugs and double-free bugs at compile time — no garbage collector needed.

For payment systems this matters because:
- No memory leaks in long-running payment processors
- No data races in concurrent transaction processing
- Predictable performance — no GC pauses during high-volume payment bursts

```rust
// This won't compile — prevents use-after-free
let payment = Payment::new(5000, "USD");
let moved = payment;
println!("{}", payment.amount); // ERROR: payment was moved
```

---

**Q: What's the difference between `&T`, `&mut T`, and `Box<T>`?**

```rust
// &T — immutable reference, can have many
fn display_payment(p: &Payment) { println!("{}", p.amount); }

// &mut T — mutable reference, only one at a time
fn update_status(p: &mut Payment, status: &str) { p.status = status.to_string(); }

// Box<T> — heap allocation, single owner
let payment: Box<Payment> = Box::new(Payment::new(5000, "USD"));
// Used for: trait objects, recursive types, large stack values
```

---

**Q: What is `Arc<Mutex<T>>` and when do you use it in payment services?**

```rust
use std::sync::{Arc, Mutex};

// Arc = Atomic Reference Counted — shared ownership across threads
// Mutex = mutual exclusion — only one thread accesses at a time

// Common in payment services for shared state:
let rate_limiter: Arc<Mutex<RateLimiter>> = Arc::new(Mutex::new(RateLimiter::new()));

// In async code, prefer Arc<tokio::sync::Mutex<T>> to avoid blocking the async runtime
let cache: Arc<tokio::sync::Mutex<HashMap<Uuid, Payment>>> =
    Arc::new(tokio::sync::Mutex::new(HashMap::new()));
```

---

**Q: Explain `async/await` in Rust. How does Tokio fit in?**

A: Rust's `async/await` is zero-cost — async functions compile to state machines with no heap allocation per await point. Tokio is the async runtime that drives these state machines, providing:
- A thread pool for executing futures
- Async I/O (TCP, files)
- Timers and channels

```rust
// This compiles to a state machine, not a thread
async fn process_payment(id: Uuid) -> Result<Payment, PaymentError> {
    let payment = fetch_from_db(id).await?;    // Yields here — no thread blocked
    let result = call_gateway(&payment).await?; // Yields here too
    update_db(id, result).await                 // And here
}
```

---

**Q: What are traits? Give a payment domain example.**

```rust
// Trait = interface / contract
pub trait PaymentGateway: Send + Sync {
    async fn charge(&self, amount: i64, currency: &str, token: &str) -> Result<String, GatewayError>;
    async fn refund(&self, gateway_id: &str, amount: i64) -> Result<String, GatewayError>;
}

// Multiple implementations
pub struct StripeGateway { api_key: String }
pub struct BraintreeGateway { merchant_id: String }

impl PaymentGateway for StripeGateway { /* ... */ }
impl PaymentGateway for BraintreeGateway { /* ... */ }

// Code that works with any gateway
pub struct PaymentService {
    gateway: Box<dyn PaymentGateway>, // Dynamic dispatch
}
```

---

**Q: What is the difference between `String` and `&str`?**

```rust
// &str — string slice, borrowed reference, lives on stack or in binary
// String — owned, heap-allocated, growable

let literal: &str = "USD";           // In binary, zero allocation
let owned: String = "USD".to_string(); // Heap allocated

// In structs: use String (owned)
struct Payment { currency: String }

// In function params: use &str (borrow, more flexible)
fn validate_currency(currency: &str) -> bool { /* ... */ }

// Both work:
validate_currency("USD");
validate_currency(&owned);
```

---

### Error Handling

**Q: When do you use `Result` vs `Option`?**

```rust
// Option<T> — value might not exist (no error)
fn find_payment(id: Uuid) -> Option<Payment> { /* ... */ }

// Result<T, E> — operation might fail with an error
fn charge_gateway(amount: i64) -> Result<String, GatewayError> { /* ... */ }

// In payment systems: almost always Result
// Option is for: optional fields, cache lookups, find operations
```

---

**Q: What is `?` operator and how does it work?**

```rust
// Without ?
fn process() -> Result<Payment, PaymentError> {
    let payment = match fetch_payment(id) {
        Ok(p) => p,
        Err(e) => return Err(PaymentError::from(e)),
    };
    Ok(payment)
}

// With ? — equivalent, much cleaner
fn process() -> Result<Payment, PaymentError> {
    let payment = fetch_payment(id)?; // Returns early on Err, auto-converts error type
    Ok(payment)
}
```

---

## Part 2: Payment Domain Questions

**Q: What is idempotency and why is it critical in payment systems?**

A: Idempotency means the same operation can be safely retried without side effects. In payments:
- Network timeouts cause clients to retry requests
- Without idempotency: customer charged twice for one order
- With idempotency: second request returns the same result as the first

Implementation: client sends a unique `Idempotency-Key` header. Server stores the key and result. On retry, returns cached result without re-processing.

```rust
// Check before processing
if let Some(existing) = find_by_idempotency_key(&key).await? {
    return Ok(existing); // Return same result, don't charge again
}
```

---

**Q: Explain the payment lifecycle (create → authorize → capture → refund).**

```
1. Create (Intent)
   - Payment record created in DB
   - Status: requires_payment_method
   - No money moved yet

2. Authorize
   - Card checked with issuing bank
   - Funds reserved (hold placed)
   - Status: authorized
   - Money NOT yet moved

3. Capture
   - Funds actually transferred
   - Status: succeeded
   - Typically done at shipping/delivery

4. Refund
   - Funds returned to customer
   - Can be partial or full
   - Status: refunded
   - Takes 3-5 business days

Why separate authorize and capture?
- E-commerce: authorize at order, capture at shipment
- Hotels: authorize at check-in, capture at check-out
- Reduces fraud risk (can cancel before capture)
```

---

**Q: What is PCI-DSS and what does it mean for your code?**

A: Payment Card Industry Data Security Standard — rules for handling card data.

Key implications for code:
1. Never store raw card numbers (PANs) — use gateway tokens
2. Never store CVV — not even temporarily
3. Never log card data — mask before logging
4. Use TLS 1.2+ for all payment data in transit
5. Encrypt card data at rest if you must store any
6. Audit logs for all access to payment data

```rust
// WRONG
tracing::info!("Processing card: {}", card_number);

// RIGHT
tracing::info!("Processing card: {}", mask_card("4242424242424242")); // → ****4242
```

---

**Q: How do you handle a payment gateway being down?**

A: Multi-layer resilience strategy:

1. **Circuit breaker** — stop sending requests to a failing gateway, fail fast
2. **Retry with backoff** — retry transient errors (timeouts, 5xx) with exponential backoff
3. **Gateway failover** — route to secondary gateway when primary is down
4. **Queue for retry** — for non-time-sensitive operations, queue and retry later
5. **Graceful degradation** — return clear error to user, don't hang

```rust
// Circuit breaker + retry + fallback
async fn charge_with_resilience(amount: i64) -> Result<String, PaymentError> {
    // Try primary gateway with circuit breaker
    match primary_circuit_breaker.call(|| stripe.charge(amount)).await {
        Ok(id) => return Ok(id),
        Err(CircuitBreakerError::Open) => {
            tracing::warn!("Primary gateway circuit open, trying fallback");
        }
        Err(CircuitBreakerError::Inner(e)) => {
            tracing::error!("Primary gateway error: {}", e);
        }
    }

    // Fallback to secondary
    braintree.charge(amount).await.map_err(PaymentError::GatewayError)
}
```

---

**Q: What is the outbox pattern and why use it?**

A: The outbox pattern guarantees that database writes and event publishing are atomic.

Problem: After writing a payment to DB, the service crashes before publishing the Kafka event. Downstream services (fraud detection, notifications) never receive the event.

Solution:
1. Write payment AND event to outbox table in the same DB transaction
2. Background worker polls outbox and publishes to Kafka
3. Mark as published after successful delivery

This guarantees at-least-once delivery without distributed transactions.

---

## Part 3: System Design Questions

**Q: Design a high-volume parking payment system for 20,000 cities.**

```
Key requirements:
- Millions of concurrent parking sessions
- Sub-second session start/end
- 99.99% uptime
- Multi-currency, multi-gateway

Architecture:

[Mobile App / Web] → [API Gateway] → [Payment Service]
                                           ↓
                                    [PostgreSQL (primary)]
                                    [PostgreSQL (read replicas)]
                                           ↓
                                    [Kafka] → [Fraud Detection]
                                           → [Notifications]
                                           → [Analytics]
                                           → [Reconciliation]

Scaling decisions:
- Horizontal scaling of Payment Service (stateless, 3-20 pods)
- Read replicas for session queries (high read:write ratio)
- Redis for idempotency keys and rate limiting
- Kafka for async event processing
- CDN for static assets

Database partitioning:
- Partition parking_sessions by city/region
- Archive sessions older than 90 days to cold storage

Multi-region:
- Active-active in EU and US
- Payments routed to nearest region
- Cross-region replication for disaster recovery
```

---

**Q: How would you implement payment reconciliation?**

```
Reconciliation = verifying our records match the gateway's records

Daily reconciliation job:
1. Fetch all payments from our DB for yesterday
2. Fetch settlement report from Stripe/Braintree
3. Match by gateway_id
4. Flag discrepancies:
   - In our DB but not in gateway report → investigate
   - In gateway report but not our DB → missing payment record
   - Amount mismatch → data integrity issue
5. Generate reconciliation report
6. Alert ops team for any unresolved discrepancies

Implementation in Rust:
- Scheduled job (cron or Tokio interval)
- Download gateway CSV/API report
- Join with our DB records
- Write discrepancies to reconciliation_issues table
- Send Slack/email alert if issues found
```

---

## Part 4: Behavioral Questions (Arrive JD Aligned)

**Q: "Tell me about a time you took ownership of a complex technical problem."**

Structure your answer around:
- The problem (payment system issue, data inconsistency, performance bottleneck)
- Your initiative (didn't wait to be assigned, proactively investigated)
- The solution (technical approach, trade-offs considered)
- The outcome (measurable impact: latency reduced, errors eliminated)

---

**Q: "How do you mentor junior engineers?"**

Arrive JD specifically asks for this. Good answer:
- Pair programming on complex features
- Code review with explanations, not just corrections
- Sharing context on why decisions were made
- Encouraging questions, creating psychological safety
- Giving ownership of small features to build confidence

---

**Q: "How do you balance long-term maintainability vs. shipping fast?"**

Good answer for a payment company:
- Payment systems have zero tolerance for correctness bugs (money involved)
- I default to correctness and maintainability for core payment flows
- I accept more pragmatic shortcuts for non-critical features (dashboards, reports)
- I use feature flags to ship incrementally without big-bang releases
- I write ADRs (Architecture Decision Records) to document trade-offs

---

## Part 5: Coding Challenges

### Challenge 1: Implement a Rate Limiter
```
Given: A payment API that should allow max 100 requests per minute per merchant
Implement: A sliding window rate limiter in Rust
Test: Concurrent requests from the same merchant
```

### Challenge 2: Idempotent Payment Processor
```
Given: A payment processing function that may be called multiple times with the same idempotency key
Implement: Ensure the payment is only processed once, return same result on retries
Test: Concurrent calls with the same key
```

### Challenge 3: Currency Conversion
```
Given: A list of transactions in different currencies
Implement: Convert all to USD using provided exchange rates
Handle: Missing rates, rounding (use integer arithmetic, not floats)
Test: Edge cases — zero amounts, very large amounts, unknown currencies
```

### Challenge 4: Transaction Reconciliation
```
Given: Two lists — our DB records and gateway settlement records
Implement: Find discrepancies (missing, extra, amount mismatches)
Return: Structured report of all discrepancies
Test: Various mismatch scenarios
```

---

## Quick Reference: Key Rust Concepts for Interviews

| Concept | One-liner |
|---------|-----------|
| Ownership | Each value has one owner; dropped when owner goes out of scope |
| Borrowing | Temporary access without ownership; `&T` immutable, `&mut T` mutable |
| Lifetimes | Compiler-verified that references don't outlive their data |
| Traits | Interfaces; define shared behavior across types |
| `Result<T,E>` | Explicit error handling; no exceptions |
| `async/await` | Zero-cost async; compiles to state machines |
| `Arc<T>` | Shared ownership across threads (atomic ref count) |
| `Mutex<T>` | Mutual exclusion for shared mutable state |
| `Send + Sync` | Thread-safety markers; required for async handlers |
| `Box<dyn Trait>` | Dynamic dispatch; runtime polymorphism |

---

## Day-Before Checklist

- [ ] Can explain ownership, borrowing, lifetimes with examples
- [ ] Can implement a basic Axum API from memory
- [ ] Can explain idempotency and implement it
- [ ] Can describe the payment lifecycle (create → authorize → capture → refund)
- [ ] Can design a scalable payment system on a whiteboard
- [ ] Know what PCI-DSS means for code
- [ ] Can explain circuit breaker pattern
- [ ] Have 2-3 stories ready for behavioral questions
- [ ] Know Arrive's products: EasyPark, RingGo, ParkMobile, Parkopedia
