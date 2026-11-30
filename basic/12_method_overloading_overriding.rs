// Java: JavaMethodOverLoading.java, JavaMethodOverRiding.java,
//       CompileTimePolymorphism_MethodOverloading.java, MethodOverLoadingCallPreferenceSequence.java,
//       RuntimePolymorphism_MethodOverriding.java, CompileTimeOrStaticPolymorphism.java,
//       RunTimeOrDynamicPolymorphism.java, WhatIsOutPut.java, InterviewMindTestSuperChild.java
// Rust: no method overloading by name — use trait default impls, generics, enum dispatch,
//       and From/Into for the equivalent patterns. Runtime polymorphism via trait objects.

// ── 1. "Overloading" via generics + Into trait  ──────────────────────────────
//       Java: add(int), add(double), add(String) — Rust: one generic fn
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T { a + b }

// overload-style via different traits (closest Rust equivalent)
trait Greet {
    fn greet(&self) -> String;
}

struct ByName(String);
struct ById(u32);

impl Greet for ByName { fn greet(&self) -> String { format!("Hello, {}!", self.0) } }
impl Greet for ById   { fn greet(&self) -> String { format!("Hello, user #{}!", self.0) } }

// ── 2. "Overloading" via enum dispatch  ──────────────────────────────────────
#[derive(Debug)]
enum Value { Int(i64), Float(f64), Text(String) }

fn print_value(v: &Value) {
    match v {
        Value::Int(n)   => println!("   int:    {}", n),
        Value::Float(f) => println!("   float:  {:.2}", f),
        Value::Text(s)  => println!("   string: {}", s),
    }
}

// ── 3. Runtime polymorphism — trait objects (Java: @Override) ────────────────
trait Animal {
    fn sound(&self) -> &str;
    fn describe(&self) -> String { format!("{} says '{}'", self.name(), self.sound()) }
    fn name(&self) -> &str;
}

struct Dog; struct Cat; struct Cow;

impl Animal for Dog { fn sound(&self) -> &str { "woof" }  fn name(&self) -> &str { "Dog"  } }
impl Animal for Cat { fn sound(&self) -> &str { "meow" }  fn name(&self) -> &str { "Cat"  } }
impl Animal for Cow { fn sound(&self) -> &str { "moo"  }  fn name(&self) -> &str { "Cow"  } }

fn make_all_sounds(animals: &[Box<dyn Animal>]) {
    for a in animals { println!("   {}", a.describe()); }
}

// ── 4. Static dispatch (compile-time) vs dynamic dispatch (runtime) ──────────
fn speak_static<A: Animal>(a: &A) { println!("   [static]  {}", a.describe()); }
fn speak_dynamic(a: &dyn Animal)  { println!("   [dynamic] {}", a.describe()); }

// ── 5. InterviewMindTest — super/child method resolution ─────────────────────
//       Java puzzle: which method gets called — parent or child?
//       Rust: trait default + override pattern
trait Base {
    fn method_a(&self) -> &str { "Base::method_a" }
    fn method_b(&self) -> &str { "Base::method_b" }
    fn show(&self) {
        // calls method_a then method_b — in Java the child override would apply
        println!("   {}, {}", self.method_a(), self.method_b());
    }
}

struct Parent;
struct Child;

impl Base for Parent {}
impl Base for Child {
    fn method_a(&self) -> &str { "Child::method_a" }   // overrides
    // method_b is inherited
}

// ── 6. ExactExecutionOrder — static initializer / constructor blocks ─────────
//       Java: static block → instance block → constructor
//       Rust: const/lazy_static → new() → methods
struct Lifecycle { name: String }

impl Lifecycle {
    // "static block" equivalent — module-level const
    const CLASS_INFO: &'static str = "Lifecycle initialized at compile time";

    fn new(name: &str) -> Self {
        println!("   [constructor] Lifecycle::new({})", name);
        Lifecycle { name: name.to_string() }
    }
    fn run(&self) { println!("   [instance method] run() on {}", self.name); }
}

fn main() {
    println!("1. Overloading via generics (add):");
    println!("   add(2i32, 3)   = {}", add(2i32, 3));
    println!("   add(2.5f64, 3.1) = {:.2}", add(2.5f64, 3.1));
    println!("   add(\"hello\" + \" rust\") = {}", "hello".to_string() + " rust");

    println!("\n2. Overloading via trait (Greet):");
    println!("   {}", ByName("Alice".into()).greet());
    println!("   {}", ById(42).greet());

    println!("\n3. Enum dispatch (overloaded print):");
    for v in [Value::Int(42), Value::Float(3.14), Value::Text("hello".into())] {
        print_value(&v);
    }

    println!("\n4. Runtime polymorphism (trait objects, @Override):");
    let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat), Box::new(Cow)];
    make_all_sounds(&animals);

    println!("\n5. Static vs dynamic dispatch:");
    speak_static(&Dog);
    speak_dynamic(&Cat);

    println!("\n6. Super/Child method resolution:");
    Parent.show();
    Child.show(); // Child::method_a + Base::method_b

    println!("\n7. Execution order:");
    println!("   {}", Lifecycle::CLASS_INFO);
    let lc = Lifecycle::new("test");
    lc.run();
}
