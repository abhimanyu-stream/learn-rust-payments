// Java: AdapterPattern.java, ProxyPattern.java, CommandPattern.java,
//       TemplateMethodPattern.java, LogggingProxy.java, CachingProxy.java,
//       SpringBootRealWorldProxy.java, BestInterviewShortListDesignPattern.java,
//       FactoryMethodAndAbstractFactory.java, AbstractFactoryPatternECommerce.java,
//       BuilderPatternCustom.java, BuilderPatternOutSide.java
// Rust: Adapter, Proxy, Command, Template Method — idiomatic trait-based implementations.

use std::collections::HashMap;

// ── 1. Adapter Pattern ────────────────────────────────────────────────────────
// Target interface (what client expects)
trait JsonSerializer { fn to_json(&self) -> String; }
// Adaptee (existing, incompatible interface)
struct XmlData { content: String }
impl XmlData {
    fn to_xml(&self) -> String { format!("<data>{}</data>", self.content) }
}
// Adapter wraps Adaptee, implements Target
struct XmlToJsonAdapter(XmlData);
impl JsonSerializer for XmlToJsonAdapter {
    fn to_json(&self) -> String {
        // strip XML tags → produce JSON (simplified)
        let inner = self.0.content.as_str();
        format!("{{\"data\":\"{}\"}}", inner)
    }
}

// ── 2. Proxy Pattern (Logging + Caching proxy) ────────────────────────────────
trait DataService { fn fetch(&self, id: u32) -> String; }

struct RealDataService;
impl DataService for RealDataService {
    fn fetch(&self, id: u32) -> String {
        println!("     [Real] fetching id={}", id);
        format!("record-{}", id)
    }
}

struct CachingProxy {
    inner: RealDataService,
    cache: std::cell::RefCell<HashMap<u32, String>>,
}
impl CachingProxy {
    fn new() -> Self { CachingProxy { inner: RealDataService, cache: Default::default() } }
}
impl DataService for CachingProxy {
    fn fetch(&self, id: u32) -> String {
        if let Some(v) = self.cache.borrow().get(&id) {
            println!("     [Cache] hit for id={}", id);
            return v.clone();
        }
        let v = self.inner.fetch(id);
        self.cache.borrow_mut().insert(id, v.clone());
        v
    }
}

struct LoggingProxy<S: DataService> { inner: S }
impl<S: DataService> DataService for LoggingProxy<S> {
    fn fetch(&self, id: u32) -> String {
        println!("     [Log] before fetch({})", id);
        let r = self.inner.fetch(id);
        println!("     [Log] after fetch({}) -> {}", id, r);
        r
    }
}

// ── 3. Command Pattern ────────────────────────────────────────────────────────
trait Command { fn execute(&self); fn undo(&self); }

struct LightOnCmd   { label: String }
struct LightOffCmd  { label: String }

impl Command for LightOnCmd  {
    fn execute(&self) { println!("     {} light ON",  self.label); }
    fn undo(&self)    { println!("     {} light OFF (undo)", self.label); }
}
impl Command for LightOffCmd {
    fn execute(&self) { println!("     {} light OFF", self.label); }
    fn undo(&self)    { println!("     {} light ON (undo)",  self.label); }
}

struct RemoteControl { history: Vec<Box<dyn Command>> }
impl RemoteControl {
    fn new() -> Self { RemoteControl { history: Vec::new() } }
    fn press(&mut self, cmd: Box<dyn Command>) { cmd.execute(); self.history.push(cmd); }
    fn undo_last(&mut self) { if let Some(cmd) = self.history.pop() { cmd.undo(); } }
}

// ── 4. Template Method Pattern ────────────────────────────────────────────────
trait DataProcessor {
    // Template method — defines the algorithm skeleton
    fn process(&self, data: &str) {
        let parsed  = self.parse(data);
        let clean   = self.transform(&parsed);
        self.save(&clean);
    }
    fn parse(&self, data: &str) -> String;
    fn transform(&self, data: &str) -> String { data.to_uppercase() } // default step
    fn save(&self, data: &str) { println!("     Saved: {}", data); }
}

struct CsvProcessor;
struct JsonProcessor;

impl DataProcessor for CsvProcessor {
    fn parse(&self, data: &str) -> String {
        data.split(',').collect::<Vec<_>>().join("|")
    }
}
impl DataProcessor for JsonProcessor {
    fn parse(&self, data: &str) -> String {
        data.trim_matches(|c| c == '{' || c == '}').to_string()
    }
    fn transform(&self, data: &str) -> String {
        format!("[processed] {}", data)
    }
}

// ── 5. Abstract Factory (ECommerce variant) ───────────────────────────────────
trait Button  { fn render(&self) -> String; }
trait Checkbox{ fn render(&self) -> String; }
trait UIFactory { fn create_button(&self) -> Box<dyn Button>; fn create_checkbox(&self) -> Box<dyn Checkbox>; }

struct WebButton; struct MobileButton;
struct WebCheckbox; struct MobileCheckbox;

impl Button   for WebButton    { fn render(&self) -> String { "Web <button>".into()   } }
impl Button   for MobileButton { fn render(&self) -> String { "Mobile [BTN]".into()   } }
impl Checkbox for WebCheckbox  { fn render(&self) -> String { "Web <checkbox>".into() } }
impl Checkbox for MobileCheckbox{ fn render(&self) -> String { "Mobile [CHK]".into() } }

struct WebFactory;
struct MobileFactory;

impl UIFactory for WebFactory {
    fn create_button(&self)   -> Box<dyn Button>   { Box::new(WebButton)    }
    fn create_checkbox(&self) -> Box<dyn Checkbox> { Box::new(WebCheckbox)  }
}
impl UIFactory for MobileFactory {
    fn create_button(&self)   -> Box<dyn Button>   { Box::new(MobileButton)   }
    fn create_checkbox(&self) -> Box<dyn Checkbox> { Box::new(MobileCheckbox) }
}

fn render_ui(factory: &dyn UIFactory) {
    println!("     {}", factory.create_button().render());
    println!("     {}", factory.create_checkbox().render());
}

fn main() {
    println!("1. Adapter Pattern (XML → JSON):");
    let adapter = XmlToJsonAdapter(XmlData { content: "hello world".into() });
    println!("   {}", adapter.to_json());

    println!("\n2. Caching + Logging Proxy:");
    let proxy = LoggingProxy { inner: CachingProxy::new() };
    proxy.fetch(1); proxy.fetch(1); proxy.fetch(2);

    println!("\n3. Command Pattern (with undo):");
    let mut remote = RemoteControl::new();
    remote.press(Box::new(LightOnCmd  { label: "Living Room".into() }));
    remote.press(Box::new(LightOffCmd { label: "Bedroom".into()     }));
    remote.undo_last();

    println!("\n4. Template Method:");
    let csv = CsvProcessor;
    let json = JsonProcessor;
    csv.process("name,age,city");
    json.process("{key:value}");

    println!("\n5. Abstract Factory (UI):");
    for factory in [&WebFactory as &dyn UIFactory, &MobileFactory as &dyn UIFactory] {
        render_ui(factory);
        println!("     ---");
    }
}
