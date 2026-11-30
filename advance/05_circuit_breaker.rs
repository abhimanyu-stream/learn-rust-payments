// Java: StepByStepWorkingOfCircuitBreaker.java, Resilience4jWithSpringBoot.md
// Rust: hand-rolled Circuit Breaker — CLOSED → OPEN → HALF_OPEN → CLOSED
//       Exactly the same state machine as Resilience4j / Hystrix, implemented in
//       pure std — ready to drop into any Axum / Actix-web middleware.

use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq)]
enum State {
    Closed,       // normal — requests pass through
    Open,         // tripped — requests fail fast
    HalfOpen,     // probe — one request allowed through
}

struct CircuitBreaker {
    state:               State,
    failure_count:       u32,
    failure_threshold:   u32,       // trips to OPEN after this many failures
    success_count:       u32,
    success_threshold:   u32,       // closes from HALF_OPEN after this many successes
    open_since:          Option<Instant>,
    reset_timeout:       Duration,  // time to wait before probing (OPEN → HALF_OPEN)
    name:                &'static str,
}

impl CircuitBreaker {
    fn new(name: &'static str, failure_threshold: u32, success_threshold: u32, reset_timeout: Duration) -> Self {
        CircuitBreaker {
            state: State::Closed,
            failure_count: 0,
            failure_threshold,
            success_count: 0,
            success_threshold,
            open_since: None,
            reset_timeout,
            name,
        }
    }

    fn call<F>(&mut self, operation: F) -> Result<String, String>
    where
        F: Fn() -> Result<String, String>,
    {
        match self.state {
            State::Open => {
                // check if reset timeout has elapsed → try HALF_OPEN
                if let Some(ts) = self.open_since {
                    if ts.elapsed() >= self.reset_timeout {
                        println!("  [{}] OPEN → HALF_OPEN (probe attempt)", self.name);
                        self.state = State::HalfOpen;
                        self.success_count = 0;
                        // fall through to execute
                    } else {
                        return Err(format!("[{}] Circuit OPEN — fast fail", self.name));
                    }
                } else {
                    return Err(format!("[{}] Circuit OPEN — fast fail", self.name));
                }
                self.execute(operation)
            }
            State::Closed | State::HalfOpen => self.execute(operation),
        }
    }

    fn execute<F>(&mut self, op: F) -> Result<String, String>
    where
        F: Fn() -> Result<String, String>,
    {
        match op() {
            Ok(resp) => {
                match self.state {
                    State::HalfOpen => {
                        self.success_count += 1;
                        if self.success_count >= self.success_threshold {
                            println!("  [{}] HALF_OPEN → CLOSED after {} successes", self.name, self.success_count);
                            self.state = State::Closed;
                            self.failure_count = 0;
                        }
                    }
                    State::Closed => { self.failure_count = 0; }
                    _ => {}
                }
                Ok(resp)
            }
            Err(e) => {
                self.failure_count += 1;
                println!("  [{}] failure #{}", self.name, self.failure_count);
                if self.state != State::Open && self.failure_count >= self.failure_threshold {
                    println!("  [{}] CLOSED → OPEN (threshold {} reached)", self.name, self.failure_threshold);
                    self.state = State::Open;
                    self.open_since = Some(Instant::now());
                }
                if self.state == State::HalfOpen {
                    self.state = State::Open;
                    self.open_since = Some(Instant::now());
                    println!("  [{}] HALF_OPEN → OPEN (probe failed)", self.name);
                }
                Err(format!("[{}] {}", self.name, e))
            }
        }
    }
}

// ---------- Shared thread-safe circuit breaker ----------
type SafeCb = Arc<Mutex<CircuitBreaker>>;

fn main() {
    let cb = CircuitBreaker::new(
        "payment-service",
        3,                           // trip after 3 failures
        2,                           // close after 2 successes in half-open
        Duration::from_millis(200),  // wait 200ms before probing
    );
    let shared: SafeCb = Arc::new(Mutex::new(cb));

    // Simulate requests (some fail)
    let scenarios: Vec<(&str, bool)> = vec![
        ("req-1 OK",   true),
        ("req-2 OK",   true),
        ("req-3 FAIL", false),
        ("req-4 FAIL", false),
        ("req-5 FAIL", false),  // trips OPEN
        ("req-6 OK",   true),   // fast fail — circuit OPEN
        ("req-7 OK",   true),   // fast fail
    ];

    for (label, succeeds) in &scenarios {
        let result = {
            let mut cb = shared.lock().unwrap();
            cb.call(|| {
                if *succeeds { Ok(format!("{} → 200 OK", label)) }
                else         { Err(format!("{} → 503 timeout", label)) }
            })
        };
        println!("  Result: {:?}", result);
    }

    // Wait for reset timeout, then probe
    println!("\n  Waiting 250ms for reset timeout...");
    thread::sleep(Duration::from_millis(250));

    // Probe: should go HALF_OPEN → CLOSED after 2 successes
    for i in 8..=11 {
        let result = {
            let mut cb = shared.lock().unwrap();
            cb.call(|| Ok(format!("req-{} OK → 200 OK", i)))
        };
        println!("  Result: {:?}", result);
    }

    println!("\n  Final state: {:?}", shared.lock().unwrap().state);
}
