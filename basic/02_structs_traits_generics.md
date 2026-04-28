# Structs, Traits, and Generics

## Overview
Learn how to model payment domain entities using structs, define behavior with traits, and write reusable code with generics.

## Table of Contents
1. [Structs for Domain Modeling](#structs-for-domain-modeling)
2. [Methods and Associated Functions](#methods-and-associated-functions)
3. [Traits for Shared Behavior](#traits-for-shared-behavior)
4. [Generics for Reusable Code](#generics-for-reusable-code)
5. [Trait Bounds and Where Clauses](#trait-bounds-and-where-clauses)

---

## Structs for Domain Modeling

### Basic Payment Entities

```rust
// Classic struct with named fields
struct Payment {
    id: String,
    amount: u64,        // Amount in cents
    currency: String,
    merchant_id: String,
    customer_id: String,
    created_at: u64,    // Unix timestamp
}

// Tuple struct for simple wrappers
struct PaymentId(String);
struct Amount(u64);
struct Currency(String);

// Unit struct for marker types
struct PendingPayment;
struct CompletedPayment;
```

### Using the New Type Pattern

The new type pattern provides type safety for payment systems:

```rust
struct MerchantId(String);
struct CustomerId(String);
struct TransactionId(String);

// This prevents mixing up IDs
fn get_merchant_payments(merchant_id: MerchantId) -> Vec<Payment> {
    // Implementation
    vec![]
}

fn main() {
    let merchant = MerchantId(String::from("MERCH_001"));
    let customer = CustomerId(String::from("CUST_001"));
    
    // This compiles
    let payments = get_merchant_payments(merchant);
    
    // This would NOT compile - type safety!
    // let payments = get_merchant_payments(customer);
}
```

### Struct with Validation

```rust
struct ValidatedPayment {
    id: String,
    amount: u64,
    currency: String,
}

impl ValidatedPayment {
    // Constructor that validates
    fn new(id: String, amount: u64, currency: String) -> Result<Self, String> {
        if amount == 0 {
            return Err("Amount must be positive".to_string());
        }
        
        if !["USD", "EUR", "GBP"].contains(&currency.as_str()) {
            return Err(format!("Unsupported currency: {}", currency));
        }
        
        Ok(ValidatedPayment { id, amount, currency })
    }
}

fn main() {
    match ValidatedPayment::new(
        String::from("PAY_001"),
        5000,
        String::from("USD")
    ) {
        Ok(payment) => println!("Valid payment created"),
        Err(e) => eprintln!("Validation error: {}", e),
    }
}
```

---

## Methods and Associated Functions

### Implementing Methods

```rust
#[derive(Debug, Clone)]
struct Transaction {
    id: String,
    amount: u64,
    currency: String,
    status: TransactionStatus,
}

#[derive(Debug, Clone, PartialEq)]
enum TransactionStatus {
    Pending,
    Authorized,
    Captured,
    Refunded,
    Failed,
}

impl Transaction {
    // Associated function (constructor)
    fn new(id: String, amount: u64, currency: String) -> Self {
        Transaction {
            id,
            amount,
            currency,
            status: TransactionStatus::Pending,
        }
    }
    
    // Method that borrows self
    fn is_completed(&self) -> bool {
        matches!(self.status, TransactionStatus::Captured | TransactionStatus::Refunded)
    }
    
    // Method that mutably borrows self
    fn authorize(&mut self) -> Result<(), String> {
        if self.status != TransactionStatus::Pending {
            return Err(format!("Cannot authorize from {:?} state", self.status));
        }
        self.status = TransactionStatus::Authorized;
        Ok(())
    }
    
    // Method that takes ownership
    fn capture(mut self) -> Result<Self, String> {
        if self.status != TransactionStatus::Authorized {
            return Err(format!("Cannot capture from {:?} state", self.status));
        }
        self.status = TransactionStatus::Captured;
        Ok(self)
    }
    
    // Method with multiple parameters
    fn refund(&mut self, refund_amount: u64) -> Result<(), String> {
        if self.status != TransactionStatus::Captured {
            return Err("Can only refund captured transactions".to_string());
        }
        
        if refund_amount > self.amount {
            return Err("Refund amount exceeds transaction amount".to_string());
        }
        
        self.status = TransactionStatus::Refunded;
        Ok(())
    }
}
```

### Builder Pattern for Complex Objects

```rust
struct PaymentRequest {
    amount: u64,
    currency: String,
    merchant_id: String,
    customer_id: Option<String>,
    description: Option<String>,
    metadata: Option<std::collections::HashMap<String, String>>,
}

struct PaymentRequestBuilder {
    amount: u64,
    currency: String,
    merchant_id: String,
    customer_id: Option<String>,
    description: Option<String>,
    metadata: Option<std::collections::HashMap<String, String>>,
}

impl PaymentRequestBuilder {
    fn new(amount: u64, currency: String, merchant_id: String) -> Self {
        PaymentRequestBuilder {
            amount,
            currency,
            merchant_id,
            customer_id: None,
            description: None,
            metadata: None,
        }
    }
    
    fn customer_id(mut self, customer_id: String) -> Self {
        self.customer_id = Some(customer_id);
        self
    }
    
    fn description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }
    
    fn metadata(mut self, metadata: std::collections::HashMap<String, String>) -> Self {
        self.metadata = Some(metadata);
        self
    }
    
    fn build(self) -> PaymentRequest {
        PaymentRequest {
            amount: self.amount,
            currency: self.currency,
            merchant_id: self.merchant_id,
            customer_id: self.customer_id,
            description: self.description,
            metadata: self.metadata,
        }
    }
}

fn main() {
    let payment = PaymentRequestBuilder::new(
        5000,
        String::from("USD"),
        String::from("MERCH_001")
    )
    .customer_id(String::from("CUST_001"))
    .description(String::from("Monthly subscription"))
    .build();
}
```

---

## Traits for Shared Behavior

### Defining Custom Traits

```rust
// Trait for entities that can be processed
trait Processable {
    fn process(&mut self) -> Result<(), String>;
    fn is_processed(&self) -> bool;
}

// Trait for entities that can be validated
trait Validatable {
    fn validate(&self) -> Result<(), Vec<String>>;
}

// Implementing traits for Transaction
impl Processable for Transaction {
    fn process(&mut self) -> Result<(), String> {
        if self.status != TransactionStatus::Pending {
            return Err("Transaction already processed".to_string());
        }
        self.status = TransactionStatus::Captured;
        Ok(())
    }
    
    fn is_processed(&self) -> bool {
        self.is_completed()
    }
}

impl Validatable for Transaction {
    fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        
        if self.amount == 0 {
            errors.push("Amount must be positive".to_string());
        }
        
        if self.currency.is_empty() {
            errors.push("Currency is required".to_string());
        }
        
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
```

### Standard Library Traits

```rust
use std::fmt;

// Implementing Display for custom formatting
impl fmt::Display for Transaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Transaction {}: {} {} - {:?}",
            self.id, self.amount, self.currency, self.status
        )
    }
}

// Implementing From for conversions
struct PaymentSummary {
    id: String,
    amount: u64,
}

impl From<Transaction> for PaymentSummary {
    fn from(transaction: Transaction) -> Self {
        PaymentSummary {
            id: transaction.id,
            amount: transaction.amount,
        }
    }
}

fn main() {
    let transaction = Transaction::new(
        String::from("TXN_001"),
        5000,
        String::from("USD")
    );
    
    // Using Display
    println!("{}", transaction);
    
    // Using From
    let summary: PaymentSummary = transaction.into();
}
```

### Trait Objects for Dynamic Dispatch

```rust
trait PaymentProcessor {
    fn process_payment(&self, amount: u64) -> Result<String, String>;
    fn get_provider_name(&self) -> &str;
}

struct StripeProcessor;
struct PayPalProcessor;

impl PaymentProcessor for StripeProcessor {
    fn process_payment(&self, amount: u64) -> Result<String, String> {
        Ok(format!("Stripe processed {} cents", amount))
    }
    
    fn get_provider_name(&self) -> &str {
        "Stripe"
    }
}

impl PaymentProcessor for PayPalProcessor {
    fn process_payment(&self, amount: u64) -> Result<String, String> {
        Ok(format!("PayPal processed {} cents", amount))
    }
    
    fn get_provider_name(&self) -> &str {
        "PayPal"
    }
}

// Using trait objects
fn process_with_provider(processor: &dyn PaymentProcessor, amount: u64) {
    println!("Using provider: {}", processor.get_provider_name());
    match processor.process_payment(amount) {
        Ok(msg) => println!("{}", msg),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn main() {
    let stripe = StripeProcessor;
    let paypal = PayPalProcessor;
    
    process_with_provider(&stripe, 5000);
    process_with_provider(&paypal, 3000);
    
    // Vector of trait objects
    let processors: Vec<Box<dyn PaymentProcessor>> = vec![
        Box::new(StripeProcessor),
        Box::new(PayPalProcessor),
    ];
    
    for processor in processors.iter() {
        process_with_provider(processor.as_ref(), 1000);
    }
}
```

---

## Generics for Reusable Code

### Generic Functions

```rust
// Generic function for processing any Processable type
fn process_item<T: Processable>(item: &mut T) -> Result<(), String> {
    item.process()
}

// Generic function with multiple trait bounds
fn validate_and_process<T: Validatable + Processable>(item: &mut T) -> Result<(), String> {
    // First validate
    item.validate()
        .map_err(|errors| errors.join(", "))?;
    
    // Then process
    item.process()
}
```

### Generic Structs

```rust
// Generic result wrapper
struct ProcessingResult<T> {
    data: T,
    processing_time_ms: u64,
    success: bool,
}

impl<T> ProcessingResult<T> {
    fn new(data: T, processing_time_ms: u64, success: bool) -> Self {
        ProcessingResult {
            data,
            processing_time_ms,
            success,
        }
    }
    
    fn is_success(&self) -> bool {
        self.success
    }
}

// Generic payment response
struct PaymentResponse<T> {
    transaction_id: String,
    status: TransactionStatus,
    data: T,
}

impl<T> PaymentResponse<T> {
    fn new(transaction_id: String, status: TransactionStatus, data: T) -> Self {
        PaymentResponse {
            transaction_id,
            status,
            data,
        }
    }
    
    // Generic method
    fn map<U, F>(self, f: F) -> PaymentResponse<U>
    where
        F: FnOnce(T) -> U,
    {
        PaymentResponse {
            transaction_id: self.transaction_id,
            status: self.status,
            data: f(self.data),
        }
    }
}
```

### Generic Enums

```rust
// Generic Result-like enum for payment operations
enum PaymentResult<T, E> {
    Success(T),
    Failure(E),
    Pending,
}

impl<T, E> PaymentResult<T, E> {
    fn is_success(&self) -> bool {
        matches!(self, PaymentResult::Success(_))
    }
    
    fn unwrap_or(self, default: T) -> T {
        match self {
            PaymentResult::Success(value) => value,
            _ => default,
        }
    }
}
```

---

## Trait Bounds and Where Clauses

### Trait Bounds in Function Signatures

```rust
use std::fmt::Display;

// Inline trait bounds
fn log_payment<T: Display + Validatable>(payment: &T) {
    println!("Payment: {}", payment);
    match payment.validate() {
        Ok(_) => println!("Valid"),
        Err(errors) => println!("Errors: {:?}", errors),
    }
}

// Where clause for complex bounds
fn process_and_log<T>(payment: &mut T) -> Result<(), String>
where
    T: Processable + Validatable + Display,
{
    println!("Processing: {}", payment);
    payment.validate().map_err(|e| e.join(", "))?;
    payment.process()?;
    println!("Processed successfully");
    Ok(())
}
```

### Associated Types in Traits

```rust
trait PaymentGateway {
    type Request;
    type Response;
    type Error;
    
    fn process(&self, request: Self::Request) -> Result<Self::Response, Self::Error>;
}

struct StripeGateway;

struct StripeRequest {
    amount: u64,
    currency: String,
}

struct StripeResponse {
    transaction_id: String,
    status: String,
}

#[derive(Debug)]
struct StripeError {
    code: String,
    message: String,
}

impl PaymentGateway for StripeGateway {
    type Request = StripeRequest;
    type Response = StripeResponse;
    type Error = StripeError;
    
    fn process(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        // Simulate processing
        Ok(StripeResponse {
            transaction_id: String::from("stripe_txn_123"),
            status: String::from("succeeded"),
        })
    }
}
```

---

## Exercises

### Exercise 1: Payment Domain Model
Create a complete payment domain model with:
- `Payment` struct with id, amount, currency, status
- `PaymentStatus` enum (Pending, Authorized, Captured, Failed, Refunded)
- Methods for state transitions with validation
- Implement `Display` and `Debug` traits

### Exercise 2: Generic Payment Processor
Build a generic payment processor:
- Create a `Processor<T>` struct that can process any type
- Implement methods: `process`, `batch_process`, `get_stats`
- Use trait bounds to ensure T implements necessary traits
- Add error handling with custom error types

### Exercise 3: Trait-Based Gateway System
Design a payment gateway system using traits:
- Define `PaymentGateway` trait with associated types
- Implement for at least 3 different gateways (Stripe, PayPal, Square)
- Create a `GatewayRouter` that can route to any gateway
- Use trait objects to store multiple gateways

### Exercise 4: Builder Pattern Implementation
Implement a builder for a complex payment request:
- Required fields: amount, currency, merchant_id
- Optional fields: customer_id, description, metadata, idempotency_key
- Add validation in the `build()` method
- Support method chaining

---

## Key Takeaways

1. **Structs model domain entities** - Use them to represent payments, transactions, merchants
2. **Traits define shared behavior** - Enable polymorphism and code reuse
3. **Generics enable type-safe reusability** - Write once, use with many types
4. **New type pattern provides type safety** - Prevent mixing up similar types (IDs, amounts)
5. **Builder pattern simplifies complex construction** - Essential for API request objects
6. **Trait objects enable runtime polymorphism** - Useful for plugin systems and gateway routing

---

## Next Steps

1. Learn about smart pointers (Box, Rc, Arc, RefCell)
2. Study error handling patterns (thiserror, anyhow)
3. Explore async traits for I/O operations
4. Practice with real payment API integrations

These concepts are fundamental to building maintainable, type-safe payment systems in Rust.
