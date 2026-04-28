# Async/Await and Tokio Runtime

## Overview
Master asynchronous programming in Rust for building high-performance, I/O-bound payment systems. Learn Tokio, the most popular async runtime for production Rust applications.

## Table of Contents
1. [Understanding Async/Await](#understanding-async-await)
2. [Tokio Runtime Basics](#tokio-runtime-basics)
3. [Async Payment Processing](#async-payment-processing)
4. [Concurrent Async Operations](#concurrent-async-operations)
5. [Error Handling in Async Code](#error-handling-in-async-code)
6. [Timeouts and Cancellation](#timeouts-and-cancellation)

---

## Understanding Async/Await

### Why Async for Payment Systems?

Payment systems are I/O-bound:
- HTTP requests to payment gateways
- Database queries
- External API calls
- Webhook deliveries

Async allows handling thousands of concurrent operations without thousands of threads.

### Setup

Add to `Cargo.toml`:
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

### Basic Async Function

```rust
use tokio::time::{sleep, Duration};

// Async function returns a Future
async fn process_payment(payment_id: String) -> Result<String, String> {
    println!("Processing payment: {}", payment_id);
    
    // Simulate async I/O operation
    sleep(Duration::from_millis(100)).await;
    
    Ok(format!("Payment {} completed", payment_id))
}

#[tokio::main]
async fn main() {
    let result = process_payment(String::from("PAY_001")).await;
    
    match result {
        Ok(msg) => println!("{}", msg),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

### Async vs Sync

```rust
// Synchronous - blocks thread
fn sync_process(id: String) -> String {
    std::thread::sleep(Duration::from_millis(100));
    format!("Processed {}", id)
}

// Asynchronous - yields to runtime
async fn async_process(id: String) -> String {
    sleep(Duration::from_millis(100)).await;
    format!("Processed {}", id)
}

#[tokio::main]
async fn main() {
    // Can run thousands of these concurrently
    let result = async_process(String::from("PAY_001")).await;
    println!("{}", result);
}
```

---

## Tokio Runtime Basics

### Runtime Configuration

```rust
// Single-threaded runtime
#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("Single-threaded runtime");
}

// Multi-threaded runtime (default)
#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    println!("Multi-threaded runtime with 4 workers");
}

// Manual runtime creation
fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    
    runtime.block_on(async {
        println!("Running in custom runtime");
    });
}
```

### Spawning Tasks

```rust
use tokio::task;

#[tokio::main]
async fn main() {
    // Spawn a task (like spawning a thread)
    let handle = task::spawn(async {
        sleep(Duration::from_millis(100)).await;
        "Task completed"
    });
    
    // Wait for task to complete
    let result = handle.await.unwrap();
    println!("{}", result);
}
```

### Multiple Concurrent Tasks

```rust
#[tokio::main]
async fn main() {
    let mut handles = vec![];
    
    for i in 0..5 {
        let handle = task::spawn(async move {
            sleep(Duration::from_millis(100)).await;
            format!("Payment {} processed", i)
        });
        handles.push(handle);
    }
    
    // Wait for all tasks
    for handle in handles {
        let result = handle.await.unwrap();
        println!("{}", result);
    }
}
```

---

## Async Payment Processing

### Payment Request Structure

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PaymentRequest {
    id: String,
    amount: u64,
    currency: String,
    merchant_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PaymentResponse {
    transaction_id: String,
    status: String,
    amount: u64,
}
```

### Async Payment Gateway Client

```rust
struct PaymentGateway {
    base_url: String,
    api_key: String,
}

impl PaymentGateway {
    fn new(base_url: String, api_key: String) -> Self {
        PaymentGateway { base_url, api_key }
    }
    
    async fn process_payment(
        &self,
        request: PaymentRequest,
    ) -> Result<PaymentResponse, String> {
        println!("Sending payment {} to gateway", request.id);
        
        // Simulate network delay
        sleep(Duration::from_millis(200)).await;
        
        // Simulate processing
        Ok(PaymentResponse {
            transaction_id: format!("TXN_{}", request.id),
            status: String::from("completed"),
            amount: request.amount,
        })
    }
    
    async fn check_status(&self, transaction_id: String) -> Result<String, String> {
        sleep(Duration::from_millis(50)).await;
        Ok(String::from("completed"))
    }
}

#[tokio::main]
async fn main() {
    let gateway = PaymentGateway::new(
        String::from("https://api.gateway.com"),
        String::from("sk_test_123"),
    );
    
    let request = PaymentRequest {
        id: String::from("PAY_001"),
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    match gateway.process_payment(request).await {
        Ok(response) => {
            println!("Payment processed: {:?}", response);
            
            // Check status
            match gateway.check_status(response.transaction_id).await {
                Ok(status) => println!("Status: {}", status),
                Err(e) => eprintln!("Status check failed: {}", e),
            }
        }
        Err(e) => eprintln!("Payment failed: {}", e),
    }
}
```

---

## Concurrent Async Operations

### Processing Multiple Payments

```rust
#[tokio::main]
async fn main() {
    let gateway = PaymentGateway::new(
        String::from("https://api.gateway.com"),
        String::from("sk_test_123"),
    );
    
    let requests = vec![
        PaymentRequest {
            id: String::from("PAY_001"),
            amount: 1000,
            currency: String::from("USD"),
            merchant_id: String::from("MERCH_001"),
        },
        PaymentRequest {
            id: String::from("PAY_002"),
            amount: 2000,
            currency: String::from("USD"),
            merchant_id: String::from("MERCH_002"),
        },
        PaymentRequest {
            id: String::from("PAY_003"),
            amount: 3000,
            currency: String::from("USD"),
            merchant_id: String::from("MERCH_003"),
        },
    ];
    
    let mut handles = vec![];
    
    for request in requests {
        let gateway_clone = gateway.clone(); // Assume Clone is implemented
        let handle = task::spawn(async move {
            gateway_clone.process_payment(request).await
        });
        handles.push(handle);
    }
    
    // Collect results
    for handle in handles {
        match handle.await {
            Ok(Ok(response)) => println!("Success: {:?}", response),
            Ok(Err(e)) => eprintln!("Payment error: {}", e),
            Err(e) => eprintln!("Task error: {}", e),
        }
    }
}
```

### Using join! for Concurrent Operations

```rust
use tokio::join;

async fn validate_payment(request: &PaymentRequest) -> Result<(), String> {
    sleep(Duration::from_millis(50)).await;
    if request.amount == 0 {
        Err("Invalid amount".to_string())
    } else {
        Ok(())
    }
}

async fn check_fraud(request: &PaymentRequest) -> Result<bool, String> {
    sleep(Duration::from_millis(100)).await;
    Ok(request.amount < 100000) // Simple fraud check
}

async fn check_merchant(merchant_id: &str) -> Result<bool, String> {
    sleep(Duration::from_millis(75)).await;
    Ok(!merchant_id.is_empty())
}

#[tokio::main]
async fn main() {
    let request = PaymentRequest {
        id: String::from("PAY_001"),
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    // Run all checks concurrently
    let (validation, fraud_check, merchant_check) = join!(
        validate_payment(&request),
        check_fraud(&request),
        check_merchant(&request.merchant_id)
    );
    
    match (validation, fraud_check, merchant_check) {
        (Ok(()), Ok(true), Ok(true)) => {
            println!("All checks passed, processing payment");
        }
        _ => {
            println!("Payment checks failed");
        }
    }
}
```

### Using select! for Racing Operations

```rust
use tokio::select;

async fn process_with_stripe(request: PaymentRequest) -> Result<PaymentResponse, String> {
    sleep(Duration::from_millis(150)).await;
    Ok(PaymentResponse {
        transaction_id: format!("stripe_{}", request.id),
        status: String::from("completed"),
        amount: request.amount,
    })
}

async fn process_with_paypal(request: PaymentRequest) -> Result<PaymentResponse, String> {
    sleep(Duration::from_millis(200)).await;
    Ok(PaymentResponse {
        transaction_id: format!("paypal_{}", request.id),
        status: String::from("completed"),
        amount: request.amount,
    })
}

#[tokio::main]
async fn main() {
    let request = PaymentRequest {
        id: String::from("PAY_001"),
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    // Race: use whichever gateway responds first
    let result = select! {
        stripe_result = process_with_stripe(request.clone()) => {
            println!("Stripe won the race");
            stripe_result
        }
        paypal_result = process_with_paypal(request.clone()) => {
            println!("PayPal won the race");
            paypal_result
        }
    };
    
    match result {
        Ok(response) => println!("Payment processed: {:?}", response),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

---

## Error Handling in Async Code

### Custom Error Types

```rust
use std::fmt;

#[derive(Debug)]
enum PaymentError {
    NetworkError(String),
    ValidationError(String),
    GatewayError(String),
    Timeout,
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PaymentError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            PaymentError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            PaymentError::GatewayError(msg) => write!(f, "Gateway error: {}", msg),
            PaymentError::Timeout => write!(f, "Operation timed out"),
        }
    }
}

impl std::error::Error for PaymentError {}

async fn process_with_errors(request: PaymentRequest) -> Result<PaymentResponse, PaymentError> {
    // Validate
    if request.amount == 0 {
        return Err(PaymentError::ValidationError(
            "Amount must be positive".to_string()
        ));
    }
    
    // Simulate processing
    sleep(Duration::from_millis(100)).await;
    
    Ok(PaymentResponse {
        transaction_id: format!("TXN_{}", request.id),
        status: String::from("completed"),
        amount: request.amount,
    })
}
```

### Retry Logic

```rust
async fn process_with_retry(
    request: PaymentRequest,
    max_retries: u32,
) -> Result<PaymentResponse, PaymentError> {
    let mut attempts = 0;
    
    loop {
        attempts += 1;
        
        match process_with_errors(request.clone()).await {
            Ok(response) => return Ok(response),
            Err(e) => {
                if attempts >= max_retries {
                    return Err(e);
                }
                
                println!("Attempt {} failed, retrying...", attempts);
                sleep(Duration::from_millis(100 * attempts as u64)).await;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let request = PaymentRequest {
        id: String::from("PAY_001"),
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    match process_with_retry(request, 3).await {
        Ok(response) => println!("Success: {:?}", response),
        Err(e) => eprintln!("Failed after retries: {}", e),
    }
}
```

---

## Timeouts and Cancellation

### Adding Timeouts

```rust
use tokio::time::timeout;

async fn slow_payment_process(request: PaymentRequest) -> Result<PaymentResponse, PaymentError> {
    // Simulate slow operation
    sleep(Duration::from_secs(5)).await;
    
    Ok(PaymentResponse {
        transaction_id: format!("TXN_{}", request.id),
        status: String::from("completed"),
        amount: request.amount,
    })
}

#[tokio::main]
async fn main() {
    let request = PaymentRequest {
        id: String::from("PAY_001"),
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    // Set 2-second timeout
    match timeout(Duration::from_secs(2), slow_payment_process(request)).await {
        Ok(Ok(response)) => println!("Success: {:?}", response),
        Ok(Err(e)) => eprintln!("Payment error: {}", e),
        Err(_) => eprintln!("Payment timed out after 2 seconds"),
    }
}
```

### Cancellation with CancellationToken

```rust
use tokio_util::sync::CancellationToken;

async fn cancellable_payment_process(
    request: PaymentRequest,
    cancel_token: CancellationToken,
) -> Result<PaymentResponse, PaymentError> {
    for i in 0..10 {
        // Check if cancelled
        if cancel_token.is_cancelled() {
            return Err(PaymentError::NetworkError("Cancelled".to_string()));
        }
        
        sleep(Duration::from_millis(100)).await;
        println!("Processing step {}/10", i + 1);
    }
    
    Ok(PaymentResponse {
        transaction_id: format!("TXN_{}", request.id),
        status: String::from("completed"),
        amount: request.amount,
    })
}

#[tokio::main]
async fn main() {
    let request = PaymentRequest {
        id: String::from("PAY_001"),
        amount: 5000,
        currency: String::from("USD"),
        merchant_id: String::from("MERCH_001"),
    };
    
    let cancel_token = CancellationToken::new();
    let cancel_token_clone = cancel_token.clone();
    
    // Spawn payment processing
    let handle = task::spawn(async move {
        cancellable_payment_process(request, cancel_token_clone).await
    });
    
    // Cancel after 500ms
    task::spawn(async move {
        sleep(Duration::from_millis(500)).await;
        cancel_token.cancel();
        println!("Cancellation requested");
    });
    
    match handle.await {
        Ok(Ok(response)) => println!("Success: {:?}", response),
        Ok(Err(e)) => eprintln!("Error: {}", e),
        Err(e) => eprintln!("Task error: {}", e),
    }
}
```

---

## Exercises

### Exercise 1: Async Payment Batch Processor
Build an async batch processor:
- Accept a vector of payment requests
- Process them concurrently (max 10 at a time)
- Implement retry logic for failures
- Return success/failure statistics

### Exercise 2: Gateway Failover System
Implement a failover system:
- Try primary gateway first
- If it fails or times out, try secondary gateway
- If both fail, try tertiary gateway
- Track which gateway succeeded

### Exercise 3: Rate-Limited Async Processor
Create a rate-limited processor:
- Process payments asynchronously
- Limit to N requests per second
- Queue excess requests
- Implement backpressure handling

### Exercise 4: Webhook Delivery System
Build an async webhook delivery system:
- Accept webhook events
- Deliver to multiple endpoints concurrently
- Implement retry with exponential backoff
- Track delivery status

---

## Key Takeaways

1. **Async for I/O-bound operations** - Perfect for payment gateway calls
2. **Tokio is the standard runtime** - Production-ready and well-supported
3. **join! for concurrent operations** - Run multiple operations in parallel
4. **select! for racing** - Use fastest gateway response
5. **Timeouts prevent hanging** - Critical for payment systems
6. **Proper error handling** - Use Result and custom error types

---

## Common Patterns

### Connection Pooling
```rust
// Use Arc to share client across tasks
let client = Arc::new(PaymentGateway::new(...));

for request in requests {
    let client = Arc::clone(&client);
    task::spawn(async move {
        client.process_payment(request).await
    });
}
```

### Graceful Shutdown
```rust
let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();

task::spawn(async move {
    shutdown_rx.await.ok();
    println!("Shutting down gracefully");
});

// Later: shutdown_tx.send(()).ok();
```

---

## Next Steps

1. Learn HTTP clients (reqwest) for real gateway integration
2. Study async database access (sqlx, tokio-postgres)
3. Build RESTful APIs with async frameworks (Axum, Actix-web)
4. Explore async streams for real-time processing

Async/await is essential for modern payment systems. Master these patterns to build high-performance, scalable payment infrastructure.
