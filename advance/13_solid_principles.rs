// Java: PracticalSOLIDWhatEachPrinciplePromotes.java, CircularDependency.java,
//       CompositionAndAggregation.md, NPlus1OneToManyManyToOne.java (N+1 avoidance),
//       DTOMapperEntity.java, ListToDTO.java
// Rust: each SOLID principle shown with concrete Rust code, then DTO/mapper pattern.

// ─────────────────────────────────────────────────────────────────────────────
// S — Single Responsibility Principle
//     each struct does exactly one thing
// ─────────────────────────────────────────────────────────────────────────────
struct OrderValidator;
struct OrderPricer;
struct OrderRepository;
struct OrderNotifier;

#[derive(Debug, Clone)]
struct Order { id: u64, item: String, qty: u32, price: f64, email: String }

impl OrderValidator  {
    fn validate(&self, o: &Order) -> Result<(), String> {
        if o.qty == 0 { return Err("qty must be > 0".into()); }
        if o.price <= 0.0 { return Err("price must be > 0".into()); }
        Ok(())
    }
}
impl OrderPricer {
    fn total(&self, o: &Order) -> f64 { o.qty as f64 * o.price }
}
impl OrderRepository {
    fn save(&self, o: &Order) { println!("   [DB] saved order #{} → {}", o.id, o.item); }
}
impl OrderNotifier {
    fn notify(&self, o: &Order, total: f64) {
        println!("   [EMAIL] sent to {} order #{} total={:.2}", o.email, o.id, total);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// O — Open/Closed Principle
//     open for extension (new types), closed for modification
// ─────────────────────────────────────────────────────────────────────────────
trait Discount { fn apply(&self, price: f64) -> f64; }

struct NoDiscount;
struct PercentDiscount(f64);
struct FlatDiscount(f64);

impl Discount for NoDiscount        { fn apply(&self, p: f64) -> f64 { p } }
impl Discount for PercentDiscount   { fn apply(&self, p: f64) -> f64 { p * (1.0 - self.0 / 100.0) } }
impl Discount for FlatDiscount      { fn apply(&self, p: f64) -> f64 { (p - self.0).max(0.0) } }

fn checkout(price: f64, discount: &dyn Discount) -> f64 { discount.apply(price) }

// ─────────────────────────────────────────────────────────────────────────────
// L — Liskov Substitution Principle
//     subtypes (trait impls) must honour the base contract
// ─────────────────────────────────────────────────────────────────────────────
trait Bird { fn fly(&self) -> &str; }

struct Eagle;
struct Parrot;

impl Bird for Eagle  { fn fly(&self) -> &str { "Eagle soaring at 3000m"  } }
impl Bird for Parrot { fn fly(&self) -> &str { "Parrot gliding gracefully" } }

fn let_it_fly(bird: &dyn Bird) { println!("   {}", bird.fly()); }

// ─────────────────────────────────────────────────────────────────────────────
// I — Interface Segregation Principle
//     many focused traits instead of one fat interface
// ─────────────────────────────────────────────────────────────────────────────
trait Readable   { fn read(&self)   -> String; }
trait Writable   { fn write(&self, data: &str); }
trait Deletable  { fn delete(&self); }

struct ReadOnlyRepo  { data: String }
struct ReadWriteRepo { data: std::cell::Cell<String> }

impl Readable for ReadOnlyRepo  { fn read(&self) -> String { self.data.clone() } }
impl Readable for ReadWriteRepo { fn read(&self) -> String { self.data.take() } }
impl Writable for ReadWriteRepo { fn write(&self, d: &str) { self.data.set(d.to_string()); println!("   wrote: {}", d); } }

// ─────────────────────────────────────────────────────────────────────────────
// D — Dependency Inversion Principle
//     depend on abstractions (traits), not concretions
// ─────────────────────────────────────────────────────────────────────────────
trait MessageBroker { fn publish(&self, msg: &str); }

struct KafkaBroker;
struct InMemoryBroker;

impl MessageBroker for KafkaBroker    { fn publish(&self, m: &str) { println!("   [Kafka] {}", m); } }
impl MessageBroker for InMemoryBroker { fn publish(&self, m: &str) { println!("   [InMem] {}", m); } }

struct EventService { broker: Box<dyn MessageBroker> }  // depends on abstraction

impl EventService {
    fn new(broker: Box<dyn MessageBroker>) -> Self { EventService { broker } }
    fn emit(&self, event: &str) { self.broker.publish(event); }
}

// ─────────────────────────────────────────────────────────────────────────────
// DTO / Entity mapper  (DTOMapperEntity.java, ListToDTO.java)
// ─────────────────────────────────────────────────────────────────────────────
#[derive(Debug, Clone)]
struct UserEntity { id: u64, username: String, password_hash: String, email: String }

#[derive(Debug)]
struct UserDto    { id: u64, username: String, email: String }  // no password_hash!

impl From<&UserEntity> for UserDto {
    fn from(e: &UserEntity) -> Self {
        UserDto { id: e.id, username: e.username.clone(), email: e.email.clone() }
    }
}

fn entities_to_dtos(entities: &[UserEntity]) -> Vec<UserDto> {
    entities.iter().map(UserDto::from).collect()
}

fn main() {
    println!("S — Single Responsibility:");
    let order = Order { id: 1, item: "Keyboard".into(), qty: 2, price: 1500.0, email: "user@rust.io".into() };
    let validator = OrderValidator;
    let pricer    = OrderPricer;
    let repo      = OrderRepository;
    let notifier  = OrderNotifier;
    validator.validate(&order).unwrap();
    let total = pricer.total(&order);
    repo.save(&order);
    notifier.notify(&order, total);

    println!("\nO — Open/Closed:");
    println!("   no discount:   {:.2}", checkout(1000.0, &NoDiscount));
    println!("   10% off:       {:.2}", checkout(1000.0, &PercentDiscount(10.0)));
    println!("   flat 200 off:  {:.2}", checkout(1000.0, &FlatDiscount(200.0)));

    println!("\nL — Liskov Substitution:");
    let birds: Vec<Box<dyn Bird>> = vec![Box::new(Eagle), Box::new(Parrot)];
    for b in &birds { let_it_fly(b.as_ref()); }

    println!("\nI — Interface Segregation:");
    let rw = ReadWriteRepo { data: std::cell::Cell::new("initial".into()) };
    rw.write("hello ISP");
    println!("   read: {}", rw.read());
    let ro = ReadOnlyRepo { data: "read-only content".into() };
    println!("   ro read: {}", ro.read());

    println!("\nD — Dependency Inversion:");
    let svc_kafka  = EventService::new(Box::new(KafkaBroker));
    let svc_inmem  = EventService::new(Box::new(InMemoryBroker));
    svc_kafka.emit("user.created");
    svc_inmem.emit("order.placed");

    println!("\nDTO / Entity Mapper:");
    let users = vec![
        UserEntity { id: 1, username: "alice".into(), password_hash: "hash1".into(), email: "alice@x.io".into() },
        UserEntity { id: 2, username: "bob".into(),   password_hash: "hash2".into(), email: "bob@x.io".into() },
    ];
    let dtos = entities_to_dtos(&users);
    for dto in &dtos { println!("   {:?}", dto); }
}
