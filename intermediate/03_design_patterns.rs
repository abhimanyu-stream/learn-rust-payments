// Java: SingletonClassLazyInitializationThreadSafe.java, BuilderPattern.java,
//       FactoryMethodPattern.java, AbstractFactoryPattern.java, ObserverPattern.java,
//       DecoratorPattern.java, StrategyPattern (NotificationStrategyPattern.java),
//       ChainOfResponsibilityPattern.java
// Rust: idiomatic equivalents — OnceLock singleton, builder, factory, strategy via
// trait objects / generics, observer with trait, decorator via wrapper types.

use std::sync::{Arc, Mutex, OnceLock};

// ---------- 1. Thread-safe Singleton (Java: static volatile + synchronized) ----------
pub struct Config {
    pub app_name: String,
    pub version: String,
}

fn config() -> &'static Config {
    static INSTANCE: OnceLock<Config> = OnceLock::new();
    INSTANCE.get_or_init(|| Config {
        app_name: "rust-service".into(),
        version: "1.0.0".into(),
    })
}

// ---------- 2. Builder ----------
#[derive(Debug, Default)]
pub struct Server {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl Server {
    pub fn builder() -> ServerBuilder {
        ServerBuilder::default()
    }
}

pub struct ServerBuilder {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl Default for ServerBuilder {
    fn default() -> Self {
        ServerBuilder { host: "localhost".into(), port: 8080, workers: 4, tls: false }
    }
}

impl ServerBuilder {
    pub fn host(mut self, h: impl Into<String>) -> Self { self.host = h.into(); self }
    pub fn port(mut self, p: u16) -> Self { self.port = p; self }
    pub fn workers(mut self, w: usize) -> Self { self.workers = w; self }
    pub fn tls(mut self, t: bool) -> Self { self.tls = t; self }
    pub fn build(self) -> Server {
        assert!(self.port > 0, "port must be > 0");
        Server { host: self.host, port: self.port, workers: self.workers, tls: self.tls }
    }
}

// ---------- 3. Strategy (Java: NotificationStrategyPattern) ----------
trait NotificationSender {
    fn send(&self, msg: &str);
}

struct EmailSender;
struct SmsSender;

impl NotificationSender for EmailSender {
    fn send(&self, msg: &str) { println!("  [EMAIL] {}", msg); }
}
impl NotificationSender for SmsSender {
    fn send(&self, msg: &str) { println!("  [SMS]   {}", msg); }
}

struct Notifier {
    channels: Vec<Box<dyn NotificationSender>>,
}

// ---------- 4. Observer ----------
trait Observer: Send {
    fn on_event(&self, event: &str);
}

struct ConsoleObserver(&'static str);
struct MetricsObserver;

impl Observer for ConsoleObserver {
    fn on_event(&self, e: &str) { println!("  [{}]: observed '{}'", self.0, e); }
}
impl Observer for MetricsObserver {
    fn on_event(&self, e: &str) { println!("  [metrics]: counter++ for '{}'", e); }
}

struct EventBus {
    observers: Mutex<Vec<Arc<dyn Observer>>>,
}

impl EventBus {
    fn new() -> Self { EventBus { observers: Mutex::new(Vec::new()) } }
    fn subscribe(&self, o: Arc<dyn Observer>) { self.observers.lock().unwrap().push(o); }
    fn publish(&self, event: &str) {
        for o in self.observers.lock().unwrap().iter() {
            o.on_event(event);
        }
    }
}

// ---------- 5. Decorator ----------
trait Logger {
    fn log(&self, msg: &str);
}

struct PlainLogger;
impl Logger for PlainLogger {
    fn log(&self, msg: &str) { println!("  log: {}", msg); }
}

struct Timestamped<L: Logger> { inner: L }
impl<L: Logger> Logger for Timestamped<L> {
    fn log(&self, msg: &str) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        self.inner.log(&format!("[{}] {}", now, msg));
    }
}

// ---------- 6. Chain of Responsibility ----------
trait Handler {
    fn handle(&self, request: &str) -> Option<String>;
    fn next(&self) -> Option<&dyn Handler>;
}

fn run_chain(h: &dyn Handler, req: &str) -> String {
    match h.handle(req) {
        Some(resp) => resp,
        None => match h.next() {
            Some(n) => run_chain(n, req),
            None => "unhandled".to_string(),
        },
    }
}

struct AuthHandler { next: Option<Box<dyn Handler>> }
impl Handler for AuthHandler {
    fn handle(&self, r: &str) -> Option<String> {
        if r.contains("token") { Some("authenticated".into()) } else { None }
    }
    fn next(&self) -> Option<&dyn Handler> { self.next.as_deref().map(|h| h as &dyn Handler) }
}

struct RateLimitHandler { next: Option<Box<dyn Handler>> }
impl Handler for RateLimitHandler {
    fn handle(&self, r: &str) -> Option<String> {
        if r.contains("limit") { Some("rate limited".into()) } else { None }
    }
    fn next(&self) -> Option<&dyn Handler> { self.next.as_deref().map(|h| h as &dyn Handler) }
}

struct FallbackHandler;
impl Handler for FallbackHandler {
    fn handle(&self, _: &str) -> Option<String> { Some("fallback ok".into()) }
    fn next(&self) -> Option<&dyn Handler> { None }
}

fn main() {
    println!("1. Singleton (OnceLock, thread-safe):");
    println!("   {} v{}", config().app_name, config().version);

    println!("\n2. Builder:");
    let s = Server::builder().host("0.0.0.0").port(9090).workers(16).tls(true).build();
    println!("   Server{{ {:?} }}", s);

    println!("\n3. Strategy (notification):");
    let n = Notifier { channels: vec![Box::new(EmailSender), Box::new(SmsSender)] };
    for c in &n.channels { c.send("server restarted"); }

    println!("\n4. Observer (event bus):");
    let bus = EventBus::new();
    bus.subscribe(Arc::new(ConsoleObserver("audit")));
    bus.subscribe(Arc::new(MetricsObserver));
    bus.publish("user.created");

    println!("\n5. Decorator (timestamped logger):");
    let logger = Timestamped { inner: PlainLogger };
    logger.log("request served");

    println!("\n6. Chain of responsibility:");
    let chain = AuthHandler { next: Some(Box::new(RateLimitHandler { next: Some(Box::new(FallbackHandler)) })) };
    println!("   'token'  -> {}", run_chain(&chain, "token"));
    println!("   'limit'  -> {}", run_chain(&chain, "limit"));
    println!("   'other'  -> {}", run_chain(&chain, "other"));
}
