# Rust Fundamentals Extended

## Overview
This module extends the basics covered in `rust_basics.txt` with deeper coverage of fundamental concepts essential for payment systems development.

## Table of Contents
1. [Advanced Ownership Patterns](#advanced-ownership-patterns)
2. [Lifetimes in Detail](#lifetimes-in-detail)
3. [Error Handling Deep Dive](#error-handling-deep-dive)
4. [Collections and Iterators](#collections-and-iterators)
5. [Pattern Matching](#pattern-matching)
6. [Modules and Crates](#modules-and-crates)

---

## Advanced Ownership Patterns

### Understanding Move Semantics in Payment Systems

In payment systems, you'll frequently work with sensitive data that should have clear ownership:

```rust
struct PaymentRequest {
    amount: u64,
    currency: String,
    merchant_id: String,
}

fn process_payment(request: PaymentRequest) -> Result<String, String> {
    // request is moved here, caller can't use it anymore
    println!("Processing payment of {} {}", request.amount, request.currency);
    Ok(format!("Payment processed for merchant {}", request.merchant_id))
}

fn main() {
    let payment = PaymentRequest {
        amount: 10000, // cents
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_123"),
    };
    
    let result = process_payment(payment);
    // payment is no longer accessible here - it was moved
    // println!("{}", payment.amount); // This would cause a compile error
}
```

### Borrowing for Read-Only Access

```rust
fn validate_payment(request: &PaymentRequest) -> bool {
    // Borrow the request, don't take ownership
    request.amount > 0 && !request.currency.is_empty()
}

fn main() {
    let payment = PaymentRequest {
        amount: 10000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_123"),
    };
    
    if validate_payment(&payment) {
        // payment is still accessible here
        let result = process_payment(payment);
    }
}
```

### Mutable Borrowing for State Changes

```rust
#[derive(Debug)]
enum PaymentStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

struct Payment {
    id: String,
    amount: u64,
    status: PaymentStatus,
}

fn update_status(payment: &mut Payment, new_status: PaymentStatus) {
    payment.status = new_status;
}

fn main() {
    let mut payment = Payment {
        id: String::from("PAY_001"),
        amount: 5000,
        status: PaymentStatus::Pending,
    };
    
    update_status(&mut payment, PaymentStatus::Processing);
    println!("Payment status: {:?}", payment.status);
}
```

---

## Lifetimes in Detail

### Why Lifetimes Matter in Payment Systems

Lifetimes ensure that references remain valid, preventing dangling pointers - critical for financial data integrity.

### Basic Lifetime Annotations

```rust
// This function returns a reference with the same lifetime as the input
fn get_currency<'a>(payment: &'a PaymentRequest) -> &'a str {
    &payment.currency
}

// Multiple lifetime parameters
fn compare_amounts<'a, 'b>(
    payment1: &'a PaymentRequest,
    payment2: &'b PaymentRequest
) -> bool {
    payment1.amount > payment2.amount
}
```

### Lifetime in Structs

```rust
// A transaction reference that holds a reference to payment data
struct TransactionRef<'a> {
    payment: &'a PaymentRequest,
    timestamp: u64,
}

impl<'a> TransactionRef<'a> {
    fn new(payment: &'a PaymentRequest, timestamp: u64) -> Self {
        TransactionRef { payment, timestamp }
    }
    
    fn get_amount(&self) -> u64 {
        self.payment.amount
    }
}
```

### Static Lifetime

```rust
// Constants with 'static lifetime - useful for configuration
const SUPPORTED_CURRENCIES: &'static [&'static str] = &["USD", "EUR", "GBP"];

fn is_currency_supported(currency: &str) -> bool {
    SUPPORTED_CURRENCIES.contains(&currency)
}
```

---

## Error Handling Deep Dive

### Result Type for Payment Operations

```rust
#[derive(Debug)]
enum PaymentError {
    InsufficientFunds,
    InvalidCurrency,
    NetworkError(String),
    DatabaseError(String),
}

fn validate_currency(currency: &str) -> Result<(), PaymentError> {
    if SUPPORTED_CURRENCIES.contains(&currency) {
        Ok(())
    } else {
        Err(PaymentError::InvalidCurrency)
    }
}

fn process_payment_safe(request: PaymentRequest) -> Result<String, PaymentError> {
    // Validate currency
    validate_currency(&request.currency)?; // ? operator propagates errors
    
    // Simulate processing
    if request.amount == 0 {
        return Err(PaymentError::InsufficientFunds);
    }
    
    Ok(format!("Payment {} processed", request.merchant_id))
}
```

### Option Type for Missing Data

```rust
use std::collections::HashMap;

struct PaymentCache {
    payments: HashMap<String, Payment>,
}

impl PaymentCache {
    fn new() -> Self {
        PaymentCache {
            payments: HashMap::new(),
        }
    }
    
    fn get_payment(&self, id: &str) -> Option<&Payment> {
        self.payments.get(id)
    }
    
    fn add_payment(&mut self, payment: Payment) {
        self.payments.insert(payment.id.clone(), payment);
    }
}

fn main() {
    let mut cache = PaymentCache::new();
    
    match cache.get_payment("PAY_001") {
        Some(payment) => println!("Found payment: {:?}", payment),
        None => println!("Payment not found"),
    }
}
```

### Combining Result and Option

```rust
fn get_payment_amount(cache: &PaymentCache, id: &str) -> Result<u64, String> {
    cache.get_payment(id)
        .map(|payment| payment.amount)
        .ok_or_else(|| format!("Payment {} not found", id))
}
```

---

## Collections and Iterators

### Vec for Transaction Lists

```rust
fn calculate_total(amounts: &Vec<u64>) -> u64 {
    amounts.iter().sum()
}

fn filter_large_payments(payments: &Vec<Payment>, threshold: u64) -> Vec<&Payment> {
    payments.iter()
        .filter(|p| p.amount > threshold)
        .collect()
}

fn main() {
    let amounts = vec![1000, 2000, 3000, 4000];
    let total = calculate_total(&amounts);
    println!("Total: {}", total);
}
```

### HashMap for Payment Lookups

```rust
use std::collections::HashMap;

struct PaymentRegistry {
    payments_by_merchant: HashMap<String, Vec<Payment>>,
}

impl PaymentRegistry {
    fn new() -> Self {
        PaymentRegistry {
            payments_by_merchant: HashMap::new(),
        }
    }
    
    fn add_payment(&mut self, merchant_id: String, payment: Payment) {
        self.payments_by_merchant
            .entry(merchant_id)
            .or_insert_with(Vec::new)
            .push(payment);
    }
    
    fn get_merchant_total(&self, merchant_id: &str) -> u64 {
        self.payments_by_merchant
            .get(merchant_id)
            .map(|payments| payments.iter().map(|p| p.amount).sum())
            .unwrap_or(0)
    }
}
```

### Iterator Patterns for Payment Processing

```rust
fn process_batch(payments: Vec<Payment>) -> Vec<Result<String, PaymentError>> {
    payments.into_iter()
        .map(|payment| {
            // Simulate processing each payment
            if payment.amount > 0 {
                Ok(format!("Processed {}", payment.id))
            } else {
                Err(PaymentError::InsufficientFunds)
            }
        })
        .collect()
}

// Chaining iterators
fn get_high_value_merchant_ids(registry: &PaymentRegistry, threshold: u64) -> Vec<String> {
    registry.payments_by_merchant
        .iter()
        .filter(|(_, payments)| {
            payments.iter().map(|p| p.amount).sum::<u64>() > threshold
        })
        .map(|(merchant_id, _)| merchant_id.clone())
        .collect()
}
```

---

## Pattern Matching

### Matching on Enums

```rust
fn handle_payment_result(result: Result<String, PaymentError>) {
    match result {
        Ok(message) => println!("Success: {}", message),
        Err(PaymentError::InsufficientFunds) => {
            println!("Error: Insufficient funds");
        }
        Err(PaymentError::InvalidCurrency) => {
            println!("Error: Currency not supported");
        }
        Err(PaymentError::NetworkError(msg)) => {
            println!("Network error: {}", msg);
        }
        Err(PaymentError::DatabaseError(msg)) => {
            println!("Database error: {}", msg);
        }
    }
}
```

### Destructuring Structs

```rust
fn print_payment_info(payment: &Payment) {
    let Payment { id, amount, status } = payment;
    println!("Payment {}: {} cents, status: {:?}", id, amount, status);
}

// Pattern matching with guards
fn categorize_payment(payment: &Payment) -> &str {
    match payment.amount {
        0 => "Zero amount",
        1..=1000 => "Small payment",
        1001..=10000 => "Medium payment",
        _ => "Large payment",
    }
}
```

### If Let for Simpler Matching

```rust
fn process_if_completed(payment: &Payment) {
    if let PaymentStatus::Completed = payment.status {
        println!("Payment {} is completed", payment.id);
    }
}

// While let for iterating
fn process_queue(queue: &mut Vec<Payment>) {
    while let Some(payment) = queue.pop() {
        println!("Processing payment {}", payment.id);
    }
}
```

---

## Modules and Crates

### Organizing Payment Code

```rust
// File: src/models.rs
pub struct PaymentRequest {
    pub amount: u64,
    pub currency: String,
    pub merchant_id: String,
}

pub enum PaymentStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

// File: src/validation.rs
use crate::models::PaymentRequest;

pub fn validate_amount(request: &PaymentRequest) -> bool {
    request.amount > 0
}

pub fn validate_currency(currency: &str) -> bool {
    ["USD", "EUR", "GBP"].contains(&currency)
}

// File: src/processing.rs
use crate::models::{PaymentRequest, PaymentStatus};
use crate::validation;

pub fn process(request: PaymentRequest) -> Result<String, String> {
    if !validation::validate_amount(&request) {
        return Err("Invalid amount".to_string());
    }
    
    if !validation::validate_currency(&request.currency) {
        return Err("Invalid currency".to_string());
    }
    
    Ok(format!("Payment processed: {}", request.merchant_id))
}

// File: src/main.rs
mod models;
mod validation;
mod processing;

use models::PaymentRequest;

fn main() {
    let request = PaymentRequest {
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    match processing::process(request) {
        Ok(msg) => println!("{}", msg),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

---

## Exercises

### Exercise 1: Payment Validator
Create a comprehensive payment validator that checks:
- Amount is positive
- Currency is supported (USD, EUR, GBP)
- Merchant ID is not empty
- Return detailed error messages

### Exercise 2: Transaction History
Build a transaction history system using Vec and HashMap:
- Store transactions by merchant ID
- Calculate total volume per merchant
- Find the top 3 merchants by volume
- Filter transactions by date range (use u64 timestamps)

### Exercise 3: Payment State Machine
Implement a payment state machine:
- States: Pending → Processing → Completed/Failed
- Only allow valid state transitions
- Track transition timestamps
- Return error for invalid transitions

### Exercise 4: Batch Processor
Create a batch payment processor:
- Accept a Vec of PaymentRequest
- Process each payment
- Collect results (success/failure)
- Calculate success rate
- Return summary statistics

---

## Key Takeaways

1. **Ownership prevents data races** - Critical for concurrent payment processing
2. **Lifetimes ensure reference validity** - Prevents dangling pointers in financial data
3. **Result/Option for explicit error handling** - No hidden exceptions in payment flows
4. **Iterators enable functional patterns** - Clean, composable payment processing pipelines
5. **Pattern matching for exhaustive handling** - Ensures all payment states are handled
6. **Modules organize domain logic** - Separates validation, processing, and models

---

## Next Steps

After mastering these fundamentals:
1. Move to structs, traits, and generics
2. Learn about smart pointers (Box, Rc, Arc)
3. Explore concurrency primitives
4. Study async/await for I/O-bound operations

These fundamentals form the foundation for building robust, safe payment systems in Rust.
