// Rust architect-level program — ownership deep-dive, lifetimes, traits, and a custom
// reference-counted smart pointer (mini-Rc), equivalent to Java's GC-managed object
// graphs but with compile-time guarantees.
// Covers: Java DeepCloningCollegeCloneableTeacher.java (deep copy vs Rc),
//         CustomImmutableClass.java (immutability), CloneExample.java

use std::cell::RefCell;
use std::rc::Rc;

// ---------- 1. Shared ownership — mini Rc (simplified Rc<T>) ----------
//            Rust's Rc allows shared ownership like Java GC references.
//            Here we show Rust's real Rc + RefCell for interior mutability.
#[derive(Debug)]
enum List {
    Cons(i32, std::rc::Rc<RefCell<List>>),
    Nil,
}

use List::{Cons, Nil};

fn shared_ownership() {
    let a = std::rc::Rc::new(RefCell::new(Cons(5, Rc::new(RefCell::new(Nil)))));
    let b = Cons(10, Rc::clone(&a));
    let c = Cons(15, Rc::clone(&a));

    // a, b, c share the tail — like Java object graph with GC
    println!("  Strong count after b and c: {}", std::rc::Rc::strong_count(&a));
    if let Cons(v, _) = &*a.borrow() { println!("  a head value = {}", v); }
    drop(b);
    println!("  Strong count after dropping b: {}", std::rc::Rc::strong_count(&a));
    drop(c);
    println!("  Strong count after dropping c: {}", std::rc::Rc::strong_count(&a));
}

// ---------- 2. Interior mutability via RefCell ----------
//            Java: mutable object referenced by an immutable reference
struct Counter { count: RefCell<u32> }

impl Counter {
    fn new() -> Self { Counter { count: RefCell::new(0) } }
    fn increment(&self) -> u32 {
        let mut c = self.count.borrow_mut();
        *c += 1;
        *c
    }
}

// ---------- 3. Immutable class (Java: CustomImmutableClass) ----------
//            Rust structs are immutable by default unless `mut` is used.
#[derive(Debug, Clone)]
struct ImmutablePoint { x: f64, y: f64 }

impl ImmutablePoint {
    fn new(x: f64, y: f64) -> Self { ImmutablePoint { x, y } }
    // "mutators" return a NEW instance instead of modifying (like Java's String)
    fn translate(&self, dx: f64, dy: f64) -> Self {
        ImmutablePoint::new(self.x + dx, self.y + dy)
    }
}

// ---------- 4. Deep vs shallow clone (Java: DeepCopyVsShallowCopy) ----------
#[derive(Clone, Debug)]
struct Address { city: String }

#[derive(Clone, Debug)]
struct PersonDeep { name: String, address: Address }

impl PersonDeep {
    // deep clone = full independent copy (Rust derives do this automatically)
    fn deep_clone(&self) -> Self { self.clone() }
}

// ---------- 5. Lifetimes — functions that borrow with explicit lifetime ----------
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() >= s2.len() { s1 } else { s2 }
}

// struct holding a reference (Java: never needed thanks to GC)
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn announce(&self) -> String {
        format!("Excerpt: {}", self.part)
    }
}

// ---------- 6. Deref / Drop — custom smart pointer ----------
struct MyBox<T> {
    value: T,
}

impl<T> MyBox<T> {
    fn new(v: T) -> Self { MyBox { value: v } }
}

// Deref enables *deref and .method() through the pointer
impl<T> std::ops::Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.value }
}

// Drop runs automatically — like Java's try-with-resources close()
impl<T> std::ops::Drop for MyBox<T> {
    fn drop(&mut self) { println!("  MyBox dropped (value released)"); }
}

fn main() {
    println!("1. Shared ownership (Rc + RefCell):");
    shared_ownership();

    println!("\n2. Interior mutability (RefCell):");
    let c = Counter::new();
    println!("  increment: {}", c.increment());
    println!("  increment: {}", c.increment());
    println!("  increment: {}", c.increment());

    println!("\n3. Immutable class:");
    let p1 = ImmutablePoint::new(1.0, 2.0);
    let p2 = p1.translate(3.0, 4.0);
    println!("  original: {:?} (unchanged)", p1);
    println!("  translated: {:?}", p2);

    println!("\n4. Deep clone:");
    let p = PersonDeep { name: "Alice".into(), address: Address { city: "Pune".into() } };
    let mut copy = p.deep_clone();
    copy.address.city = "Mumbai".into();
    println!("  original: {:?} (city unchanged)", p);
    println!("  copy:     {:?}", copy);

    println!("\n5. Lifetimes:");
    let s1 = String::from("long string is long");
    let s2 = "short";
    let result = longest(&s1, s2);
    println!("  longest: {}", result);
    let ex = Excerpt { part: "hello lifetimes" };
    println!("  {}", ex.announce());

    println!("\n6. Custom smart pointer (Deref + Drop):");
    {
        let b = MyBox::new(42_i32);
        println!("  *b = {}", *b);
        println!("  b + 1 = {}", *b + 1);
        let s = MyBox::new(String::from("inside MyBox"));
        println!("  inner len = {}", s.len()); // auto-deref
        println!("  (leaving scope)");
    }
    println!("  scope exited — Drops already ran above");
}
