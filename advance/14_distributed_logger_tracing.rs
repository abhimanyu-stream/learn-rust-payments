// Java: LoggerSystem.java, LoggerDistributed.java, LogggingProxy.java,
//       MicroservicesEnvironmentUsingZipkinForDistributedTracingTraceIdAndSpanId.java,
//       HourlyTaskSchedulerApp.java, RouteValidatorUsingStreamAPI.java
// Rust: structured logger with levels, distributed trace context (TraceId/SpanId),
//       hourly scheduler loop, route validator — all std-only.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

// ── Trace context (Zipkin-style) ──────────────────────────────────────────────
#[derive(Debug, Clone)]
struct TraceContext {
    trace_id: u64,
    span_id:  u64,
    parent_span_id: Option<u64>,
}

impl TraceContext {
    fn new() -> Self {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        TraceContext { trace_id: ts ^ 0xDEAD_BEEF_1234_5678, span_id: ts & 0xFFFF_FFFF, parent_span_id: None }
    }
    fn child_span(&self) -> Self {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        TraceContext {
            trace_id: self.trace_id,
            span_id:  ts & 0xFFFF_FFFF,
            parent_span_id: Some(self.span_id),
        }
    }
}

// ── Log level ─────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, PartialEq, PartialOrd)]
enum LogLevel { DEBUG, INFO, WARN, ERROR }

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:5}", format!("{:?}", self))
    }
}

// ── Structured Logger ─────────────────────────────────────────────────────────
struct Logger {
    service:   String,
    min_level: LogLevel,
    buffer:    Arc<Mutex<Vec<String>>>,
}

impl Logger {
    fn new(service: &str, min_level: LogLevel) -> Self {
        Logger { service: service.into(), min_level, buffer: Arc::new(Mutex::new(Vec::new())) }
    }

    fn log(&self, level: LogLevel, ctx: Option<&TraceContext>, msg: &str) {
        if level < self.min_level { return; }
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let trace_part = ctx.map(|c| format!(" traceId={:x} spanId={:x}", c.trace_id, c.span_id))
                            .unwrap_or_default();
        let line = format!("[{}] [{}] [{}]{} {}", ts, level, self.service, trace_part, msg);
        println!("   {}", line);
        self.buffer.lock().unwrap().push(line);
    }

    fn info (&self, ctx: Option<&TraceContext>, msg: &str) { self.log(LogLevel::INFO,  ctx, msg); }
    fn warn (&self, ctx: Option<&TraceContext>, msg: &str) { self.log(LogLevel::WARN,  ctx, msg); }
    fn error(&self, ctx: Option<&TraceContext>, msg: &str) { self.log(LogLevel::ERROR, ctx, msg); }
    fn debug(&self, ctx: Option<&TraceContext>, msg: &str) { self.log(LogLevel::DEBUG, ctx, msg); }

    fn flush(&self) -> Vec<String> { self.buffer.lock().unwrap().drain(..).collect() }
}

// ── Route Validator (RouteValidatorUsingStreamAPI.java) ───────────────────────
struct RouteValidator {
    public_routes: Vec<String>,
}

impl RouteValidator {
    fn new(public: &[&str]) -> Self {
        RouteValidator { public_routes: public.iter().map(|s| s.to_string()).collect() }
    }

    fn is_secured(&self, path: &str) -> bool {
        !self.public_routes.iter().any(|r| path.starts_with(r.as_str()))
    }

    fn validate_all<'a>(&self, paths: &'a [&'a str]) -> Vec<(&'a str, bool)> {
        paths.iter().map(|&p| (p, self.is_secured(p))).collect()
    }
}

// ── Hourly task scheduler (HourlyTaskSchedulerApp.java) ───────────────────────
//    We simulate it without actually sleeping 1 hour — 1 "tick" = 100ms here.
struct Scheduler {
    tasks: Vec<(String, Box<dyn Fn() + Send>)>,
}

impl Scheduler {
    fn new() -> Self { Scheduler { tasks: Vec::new() } }
    fn register<F: Fn() + Send + 'static>(&mut self, name: &str, task: F) {
        self.tasks.push((name.to_string(), Box::new(task)));
    }
    fn run_once(&self) {
        println!("   [Scheduler] running {} tasks", self.tasks.len());
        for (name, task) in &self.tasks {
            println!("   [Task:{}] start", name);
            task();
            println!("   [Task:{}] done", name);
        }
    }
}

fn main() {
    println!("1. Structured Distributed Logger (Zipkin trace context):");
    let logger = Logger::new("order-service", LogLevel::DEBUG);
    let root_ctx = TraceContext::new();
    logger.info (Some(&root_ctx), "request received POST /api/orders");
    logger.debug(Some(&root_ctx), "validating payload");

    let child_ctx = root_ctx.child_span();
    logger.info (Some(&child_ctx), "calling inventory-service");
    logger.warn (Some(&child_ctx), "inventory response slow (>500ms)");
    logger.error(Some(&child_ctx), "payment gateway timeout");

    let flushed = logger.flush();
    println!("   flushed {} log entries", flushed.len());

    println!("\n2. Multi-service trace propagation:");
    let services = ["gateway", "auth-service", "product-service", "cart-service"];
    let root = TraceContext::new();
    let mut ctx = root.clone();
    for svc in &services {
        let log = Logger::new(svc, LogLevel::INFO);
        log.info(Some(&ctx), &format!("handling request in {}", svc));
        ctx = ctx.child_span();
    }

    println!("\n3. Route Validator:");
    let validator = RouteValidator::new(&["/api/auth", "/api/public", "/health"]);
    let paths = ["/api/auth/login", "/api/orders", "/api/public/items",
                 "/health", "/api/admin/users", "/api/payments"];
    for (path, secured) in validator.validate_all(&paths) {
        println!("   {:30} secured={}", path, secured);
    }

    println!("\n4. Hourly Task Scheduler (1 tick simulation):");
    let counter = Arc::new(Mutex::new(0_u32));
    let mut scheduler = Scheduler::new();

    let c1 = Arc::clone(&counter);
    scheduler.register("metrics-flush", move || {
        *c1.lock().unwrap() += 1;
        println!("       metrics flushed to Prometheus");
    });
    scheduler.register("cache-evict", || {
        println!("       expired cache entries removed");
    });
    let c2 = Arc::clone(&counter);
    scheduler.register("health-check", move || {
        println!("       health check ok (ran {} times so far)", c2.lock().unwrap());
    });

    scheduler.run_once();
    println!("   total task runs counted: {}", counter.lock().unwrap());
}
