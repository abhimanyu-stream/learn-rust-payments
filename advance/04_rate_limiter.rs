// Java: BulkheadPatternAndSemaphore.md, StepByStepWorkingOfCircuitBreaker.java
// Rust: Three classic rate-limiting algorithms — Token Bucket, Sliding Window Counter,
//       Leaky Bucket — all with std::sync only. Used in real Rust backend services.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
    thread,
};

// ─────────────────────────── 1. Token Bucket ───────────────────────────
// refills `rate` tokens per second up to `capacity`
struct TokenBucket {
    capacity:   u32,
    tokens:     f64,
    rate:       f64,  // tokens / second
    last_refill: Instant,
}

impl TokenBucket {
    fn new(capacity: u32, rate_per_sec: f64) -> Self {
        TokenBucket { capacity, tokens: capacity as f64, rate: rate_per_sec, last_refill: Instant::now() }
    }

    fn allow(&mut self, n: u32) -> bool {
        let now = Instant::now();
        let elapsed = (now - self.last_refill).as_secs_f64();
        self.tokens = (self.tokens + elapsed * self.rate).min(self.capacity as f64);
        self.last_refill = now;
        if self.tokens >= n as f64 {
            self.tokens -= n as f64;
            true
        } else {
            false
        }
    }
}

// ─────────────────────────── 2. Sliding Window Counter ──────────────────
struct SlidingWindowCounter {
    window:    Duration,
    limit:     usize,
    timestamps: VecDeque<Instant>,
}

impl SlidingWindowCounter {
    fn new(limit: usize, window: Duration) -> Self {
        SlidingWindowCounter { window, limit, timestamps: VecDeque::new() }
    }

    fn allow(&mut self) -> bool {
        let now = Instant::now();
        // evict entries older than the window
        while let Some(&front) = self.timestamps.front() {
            if now.duration_since(front) > self.window { self.timestamps.pop_front(); } else { break; }
        }
        if self.timestamps.len() < self.limit {
            self.timestamps.push_back(now);
            true
        } else {
            false
        }
    }
}

// ─────────────────────────── 3. Leaky Bucket ────────────────────────────
struct LeakyBucket {
    capacity:  u32,
    queue:     u32,       // current water level
    leak_rate: f64,       // requests drained / second
    last_tick: Instant,
}

impl LeakyBucket {
    fn new(capacity: u32, leak_per_sec: f64) -> Self {
        LeakyBucket { capacity, queue: 0, leak_rate: leak_per_sec, last_tick: Instant::now() }
    }

    fn allow(&mut self) -> bool {
        let now = Instant::now();
        let elapsed = (now - self.last_tick).as_secs_f64();
        let drained = (elapsed * self.leak_rate) as u32;
        self.queue = self.queue.saturating_sub(drained);
        self.last_tick = now;
        if self.queue < self.capacity {
            self.queue += 1;
            true
        } else {
            false
        }
    }
}

// ─────────────────────────── 4. Thread-safe wrapper (Arc<Mutex<T>>) ─────
fn thread_safe_token_bucket() {
    let bucket = Arc::new(Mutex::new(TokenBucket::new(5, 2.0)));
    let handles: Vec<_> = (0..8).map(|i| {
        let b = Arc::clone(&bucket);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(i * 50));
            let allowed = b.lock().unwrap().allow(1);
            println!("  Request-{}: {}", i, if allowed { "✓ allowed" } else { "✗ throttled" });
        })
    }).collect();
    for h in handles { h.join().unwrap(); }
}

fn main() {
    println!("1. Token Bucket (cap=5, rate=2/s):");
    let mut tb = TokenBucket::new(5, 2.0);
    for i in 0..8 {
        let ok = tb.allow(1);
        println!("  req-{}: {}", i, if ok { "✓" } else { "✗" });
        if i == 4 { thread::sleep(Duration::from_secs(2)); }
    }

    println!("\n2. Sliding Window Counter (limit=3, window=1s):");
    let mut sw = SlidingWindowCounter::new(3, Duration::from_secs(1));
    for i in 0..5 {
        println!("  req-{}: {}", i, if sw.allow() { "✓" } else { "✗" });
    }
    thread::sleep(Duration::from_secs(1));
    println!("  (after 1s) req-5: {}", if sw.allow() { "✓" } else { "✗" });

    println!("\n3. Leaky Bucket (cap=3, leak=2/s):");
    let mut lb = LeakyBucket::new(3, 2.0);
    for i in 0..5 {
        println!("  req-{}: {}", i, if lb.allow() { "✓" } else { "✗" });
    }
    thread::sleep(Duration::from_millis(1500));
    println!("  (after 1.5s) req-5: {}", if lb.allow() { "✓" } else { "✗" });

    println!("\n4. Thread-safe Token Bucket (8 concurrent threads):");
    thread_safe_token_bucket();
}
