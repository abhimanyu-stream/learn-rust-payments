# Concurrency Basics in Rust

## Overview
Learn Rust's fearless concurrency model - essential for high-throughput payment systems that process thousands of transactions concurrently.

## Table of Contents
1. [Why Concurrency Matters in Payment Systems](#why-concurrency-matters)
2. [Threads and Thread Safety](#threads-and-thread-safety)
3. [Message Passing with Channels](#message-passing-with-channels)
4. [Shared State with Mutex and Arc](#shared-state-with-mutex-and-arc)
5. [Concurrency Patterns for Payments](#concurrency-patterns-for-payments)

---

## Why Concurrency Matters

### Payment System Requirements

Modern payment systems must:
- Process thousands of transactions per second
- Handle multiple payment gateways simultaneously
- Perform real-time fraud detection
- Update multiple databases concurrently
- Respond to webhooks from various providers

Rust's ownership system prevents data races at compile time, making concurrent payment processing safe.

---

## Threads and Thread Safety

### Creating Threads

```rust
use std::thread;
use std::time::Duration;

fn main() {
    // Spawn a thread
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("Processing payment {} in spawned thread", i);
            thread::sleep(Duration::from_millis(100));
        }
    });
    
    // Main thread continues
    for i in 1..3 {
        println!("Main thread: {}", i);
        thread::sleep(Duration::from_millis(150));
    }
    
    // Wait for spawned thread to finish
    handle.join().unwrap();
}
```

### Moving Data into Threads

```rust
struct Payment {
    id: String,
    amount: u64,
}

fn process_payment(payment: Payment) {
    println!("Processing payment {} for {} cents", payment.id, payment.amount);
    thread::sleep(Duration::from_millis(100));
    println!("Payment {} completed", payment.id);
}

fn main() {
    let payment = Payment {
        id: String::from("PAY_001"),
        amount: 5000,
    };
    
    // Move payment into thread
    let handle = thread::spawn(move || {
        process_payment(payment);
    });
    
    // payment is no longer accessible here
    handle.join().unwrap();
}
```

### Processing Multiple Payments Concurrently

```rust
fn main() {
    let payments = vec![
        Payment { id: String::from("PAY_001"), amount: 1000 },
        Payment { id: String::from("PAY_002"), amount: 2000 },
        Payment { id: String::from("PAY_003"), amount: 3000 },
    ];
    
    let mut handles = vec![];
    
    for payment in payments {
        let handle = thread::spawn(move || {
            process_payment(payment);
        });
        handles.push(handle);
    }
    
    // Wait for all threads to complete
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("All payments processed");
}
```

---

## Message Passing with Channels

### Basic Channel Usage

```rust
use std::sync::mpsc;

fn main() {
    // Create a channel
    let (tx, rx) = mpsc::channel();
    
    // Spawn thread that sends messages
    thread::spawn(move || {
        let payments = vec![
            String::from("PAY_001"),
            String::from("PAY_002"),
            String::from("PAY_003"),
        ];
        
        for payment_id in payments {
            tx.send(payment_id).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });
    
    // Receive messages in main thread
    for received in rx {
        println!("Received payment: {}", received);
    }
}
```

### Payment Processing Pipeline

```rust
#[derive(Debug, Clone)]
struct PaymentRequest {
    id: String,
    amount: u64,
    merchant_id: String,
}

#[derive(Debug)]
struct ProcessedPayment {
    id: String,
    amount: u64,
    status: String,
}

fn main() {
    let (request_tx, request_rx) = mpsc::channel();
    let (result_tx, result_rx) = mpsc::channel();
    
    // Worker thread: processes payments
    thread::spawn(move || {
        for request in request_rx {
            let PaymentRequest { id, amount, merchant_id } = request;
            
            // Simulate processing
            thread::sleep(Duration::from_millis(50));
            
            let processed = ProcessedPayment {
                id: id.clone(),
                amount,
                status: String::from("completed"),
            };
            
            result_tx.send(processed).unwrap();
        }
    });
    
    // Send payment requests
    let requests = vec![
        PaymentRequest {
            id: String::from("PAY_001"),
            amount: 1000,
            merchant_id: String::from("MERCH_001"),
        },
        PaymentRequest {
            id: String::from("PAY_002"),
            amount: 2000,
            merchant_id: String::from("MERCH_002"),
        },
    ];
    
    for request in requests {
        request_tx.send(request).unwrap();
    }
    
    // Drop sender to close channel
    drop(request_tx);
    
    // Collect results
    for result in result_rx {
        println!("Processed: {:?}", result);
    }
}
```

### Multiple Producers

```rust
fn main() {
    let (tx, rx) = mpsc::channel();
    
    // Multiple payment processors
    for processor_id in 0..3 {
        let tx_clone = tx.clone();
        
        thread::spawn(move || {
            for i in 0..2 {
                let payment_id = format!("PROC{}_PAY{}", processor_id, i);
                tx_clone.send(payment_id).unwrap();
                thread::sleep(Duration::from_millis(100));
            }
        });
    }
    
    // Drop original sender
    drop(tx);
    
    // Receive from all processors
    for payment_id in rx {
        println!("Received: {}", payment_id);
    }
}
```

---

## Shared State with Mutex and Arc

### Mutex for Exclusive Access

```rust
use std::sync::Mutex;

fn main() {
    let counter = Mutex::new(0);
    
    {
        let mut num = counter.lock().unwrap();
        *num += 1;
    } // Lock is released here
    
    println!("Counter: {}", counter.lock().unwrap());
}
```

### Arc for Shared Ownership

```rust
use std::sync::{Arc, Mutex};

fn main() {
    // Arc allows multiple ownership, Mutex allows mutation
    let payment_count = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    
    for _ in 0..10 {
        let payment_count = Arc::clone(&payment_count);
        
        let handle = thread::spawn(move || {
            let mut count = payment_count.lock().unwrap();
            *count += 1;
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("Total payments: {}", *payment_count.lock().unwrap());
}
```

### Shared Payment Statistics

```rust
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct PaymentStats {
    total_count: u64,
    total_amount: u64,
    by_merchant: HashMap<String, u64>,
}

impl PaymentStats {
    fn new() -> Self {
        PaymentStats {
            total_count: 0,
            total_amount: 0,
            by_merchant: HashMap::new(),
        }
    }
    
    fn record_payment(&mut self, merchant_id: String, amount: u64) {
        self.total_count += 1;
        self.total_amount += amount;
        *self.by_merchant.entry(merchant_id).or_insert(0) += amount;
    }
}

fn main() {
    let stats = Arc::new(Mutex::new(PaymentStats::new()));
    let mut handles = vec![];
    
    let payments = vec![
        (String::from("MERCH_001"), 1000),
        (String::from("MERCH_002"), 2000),
        (String::from("MERCH_001"), 1500),
        (String::from("MERCH_003"), 3000),
    ];
    
    for (merchant_id, amount) in payments {
        let stats = Arc::clone(&stats);
        
        let handle = thread::spawn(move || {
            // Simulate processing time
            thread::sleep(Duration::from_millis(50));
            
            let mut stats = stats.lock().unwrap();
            stats.record_payment(merchant_id, amount);
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    let final_stats = stats.lock().unwrap();
    println!("Total payments: {}", final_stats.total_count);
    println!("Total amount: {} cents", final_stats.total_amount);
    println!("By merchant: {:?}", final_stats.by_merchant);
}
```

---

## Concurrency Patterns for Payments

### Worker Pool Pattern

```rust
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

struct WorkerPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl WorkerPool {
    fn new(size: usize) -> WorkerPool {
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        
        let mut workers = Vec::with_capacity(size);
        
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }
        
        WorkerPool { workers, sender }
    }
    
    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.send(job).unwrap();
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv();
            
            match job {
                Ok(job) => {
                    println!("Worker {} processing job", id);
                    job();
                }
                Err(_) => {
                    println!("Worker {} shutting down", id);
                    break;
                }
            }
        });
        
        Worker {
            id,
            thread: Some(thread),
        }
    }
}

fn main() {
    let pool = WorkerPool::new(4);
    
    for i in 0..8 {
        pool.execute(move || {
            println!("Processing payment {}", i);
            thread::sleep(Duration::from_millis(100));
            println!("Payment {} completed", i);
        });
    }
    
    thread::sleep(Duration::from_secs(2));
}
```

### Fan-Out Pattern for Multiple Gateways

```rust
fn process_with_multiple_gateways(payment_id: String, amount: u64) {
    let (tx, rx) = mpsc::channel();
    
    let gateways = vec!["Stripe", "PayPal", "Square"];
    
    // Fan out: send to all gateways
    for gateway in gateways {
        let tx = tx.clone();
        let payment_id = payment_id.clone();
        
        thread::spawn(move || {
            // Simulate gateway processing
            thread::sleep(Duration::from_millis(100));
            let result = format!("{} processed payment {} for {} cents", 
                               gateway, payment_id, amount);
            tx.send(result).unwrap();
        });
    }
    
    drop(tx);
    
    // Collect results
    for result in rx {
        println!("{}", result);
    }
}

fn main() {
    process_with_multiple_gateways(String::from("PAY_001"), 5000);
}
```

### Rate Limiting with Shared State

```rust
use std::time::{Duration, Instant};

struct RateLimiter {
    max_requests: usize,
    window: Duration,
    requests: Arc<Mutex<Vec<Instant>>>,
}

impl RateLimiter {
    fn new(max_requests: usize, window: Duration) -> Self {
        RateLimiter {
            max_requests,
            window,
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }
    
    fn allow_request(&self) -> bool {
        let mut requests = self.requests.lock().unwrap();
        let now = Instant::now();
        
        // Remove old requests outside the window
        requests.retain(|&time| now.duration_since(time) < self.window);
        
        if requests.len() < self.max_requests {
            requests.push(now);
            true
        } else {
            false
        }
    }
}

fn main() {
    let limiter = Arc::new(RateLimiter::new(5, Duration::from_secs(1)));
    let mut handles = vec![];
    
    for i in 0..10 {
        let limiter = Arc::clone(&limiter);
        
        let handle = thread::spawn(move || {
            if limiter.allow_request() {
                println!("Request {} allowed", i);
            } else {
                println!("Request {} rate limited", i);
            }
        });
        
        handles.push(handle);
        thread::sleep(Duration::from_millis(100));
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
}
```

---

## Exercises

### Exercise 1: Concurrent Payment Processor
Build a concurrent payment processor:
- Accept a vector of payment requests
- Process them concurrently using threads
- Collect results and calculate success rate
- Handle errors gracefully

### Exercise 2: Payment Queue System
Implement a payment queue:
- Use channels to create a producer-consumer pattern
- Multiple producers add payments to queue
- Multiple workers process payments
- Track processing statistics (total, success, failure)

### Exercise 3: Shared Payment Cache
Create a thread-safe payment cache:
- Use Arc<Mutex<HashMap>> for storage
- Implement get, set, and delete operations
- Support concurrent access from multiple threads
- Add expiration logic (bonus)

### Exercise 4: Gateway Load Balancer
Build a simple load balancer:
- Maintain a pool of gateway connections
- Distribute payments across gateways
- Track gateway health (success/failure rate)
- Implement retry logic for failed payments

---

## Key Takeaways

1. **Ownership prevents data races** - Rust's compiler ensures thread safety
2. **Channels for message passing** - Ideal for pipeline architectures
3. **Mutex + Arc for shared state** - When multiple threads need to modify data
4. **Worker pools for throughput** - Process many payments concurrently
5. **Rate limiting protects systems** - Prevent overwhelming downstream services
6. **Fan-out for redundancy** - Try multiple gateways simultaneously

---

## Common Pitfalls

### Deadlocks
```rust
// BAD: Can cause deadlock
let mutex1 = Arc::new(Mutex::new(0));
let mutex2 = Arc::new(Mutex::new(0));

// Thread 1: locks mutex1 then mutex2
// Thread 2: locks mutex2 then mutex1
// = DEADLOCK

// GOOD: Always acquire locks in the same order
```

### Holding Locks Too Long
```rust
// BAD: Holds lock during slow operation
let mut data = mutex.lock().unwrap();
expensive_operation(); // Lock held here!
*data += 1;

// GOOD: Release lock before slow operation
{
    let mut data = mutex.lock().unwrap();
    *data += 1;
} // Lock released
expensive_operation();
```

---

## Next Steps

1. Learn async/await for I/O-bound operations
2. Study Tokio runtime for async concurrency
3. Explore concurrent data structures (DashMap, etc.)
4. Practice with real payment gateway integrations

Concurrency is essential for high-performance payment systems. Master these patterns to build scalable, safe payment infrastructure.
