// Java: AchievingAbstractionInJava.java, EncapsulationInJava.java, InheritanceInJava.java,
//       CompileTimePolymorphism_MethodOverloading.java, RuntimePolymorphism_MethodOverriding.java,
//       DiamondProblemSolvingApproach.java, Shapes.java, CompareConcept.java
// Rust: structs, trait objects, generics, default impl, operator overloading — equivalent to
//       Java OOP pillars. Rust has no inheritance; we use traits + composition instead.

use std::fmt;

// ---------- Encapsulation — private fields, public getters/setters ----------
pub struct BankAccount {
    owner:   String,
    balance: f64,   // private — no direct access
}

impl BankAccount {
    pub fn new(owner: impl Into<String>, initial: f64) -> Self {
        BankAccount { owner: owner.into(), balance: initial.max(0.0) }
    }
    pub fn deposit(&mut self, amount: f64) { if amount > 0.0 { self.balance += amount; } }
    pub fn withdraw(&mut self, amount: f64) -> Result<(), String> {
        if amount > self.balance { return Err("insufficient funds".into()); }
        self.balance -= amount;
        Ok(())
    }
    pub fn balance(&self) -> f64 { self.balance }
}

// ---------- Abstraction via Traits (Java: abstract class / interface) ----------
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
    fn name(&self) -> &str;
    // default impl — Java: concrete method in abstract class
    fn describe(&self) {
        println!("  {} — area={:.2}, perimeter={:.2}", self.name(), self.area(), self.perimeter());
    }
}

struct Circle   { radius: f64 }
struct Rectangle { width: f64, height: f64 }
struct Triangle { a: f64, b: f64, c: f64 }

impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius }
    fn perimeter(&self) -> f64 { 2.0 * std::f64::consts::PI * self.radius }
    fn name(&self) -> &str { "Circle" }
}
impl Shape for Rectangle {
    fn area(&self) -> f64 { self.width * self.height }
    fn perimeter(&self) -> f64 { 2.0 * (self.width + self.height) }
    fn name(&self) -> &str { "Rectangle" }
}
impl Shape for Triangle {
    fn area(&self) -> f64 {
        let s = (self.a + self.b + self.c) / 2.0;
        (s * (s-self.a) * (s-self.b) * (s-self.c)).sqrt()
    }
    fn perimeter(&self) -> f64 { self.a + self.b + self.c }
    fn name(&self) -> &str { "Triangle" }
}

// ---------- Polymorphism — trait objects (Java: List<Shape> shapes) ----------
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// ---------- Generics (Java: <T extends Comparable<T>>) ----------
fn max_of<T: PartialOrd>(a: T, b: T) -> T { if a >= b { a } else { b } }

fn largest_in<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut m = list[0];
    for &x in &list[1..] { if x > m { m = x; } }
    m
}

// ---------- Generic struct with trait bound ----------
#[derive(Debug)]
struct Pair<T> { first: T, second: T }

impl<T: PartialOrd + fmt::Display> Pair<T> {
    fn new(first: T, second: T) -> Self { Pair { first, second } }
    fn larger(&self) -> &T { if self.first >= self.second { &self.first } else { &self.second } }
}

// ---------- Composition (Java: Composition_Has_A.java) ----------
struct Engine  { horsepower: u32 }
struct Car {
    model:  String,
    engine: Engine,  // has-a, not is-a
}
impl Car {
    fn start(&self) -> String {
        format!("{} engine started ({} HP)", self.model, self.engine.horsepower)
    }
}

// ---------- Operator overloading (Java: no equivalent without workaround) ----------
#[derive(Debug, Clone, Copy)]
struct Vector2D { x: f64, y: f64 }

impl std::ops::Add for Vector2D {
    type Output = Self;
    fn add(self, o: Self) -> Self { Vector2D { x: self.x + o.x, y: self.y + o.y } }
}
impl fmt::Display for Vector2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    // Encapsulation
    println!("1. Encapsulation:");
    let mut acc = BankAccount::new("Alice", 1000.0);
    acc.deposit(500.0);
    println!("   Balance after deposit: {}", acc.balance());
    println!("   Withdraw 200: {:?}", acc.withdraw(200.0));
    println!("   Withdraw 2000: {:?}", acc.withdraw(2000.0));

    // Abstraction + polymorphism
    println!("\n2. Abstraction + Polymorphism (trait objects):");
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rectangle { width: 4.0, height: 6.0 }),
        Box::new(Triangle { a: 3.0, b: 4.0, c: 5.0 }),
    ];
    for s in &shapes { s.describe(); }
    println!("   Total area: {:.2}", total_area(&shapes));

    // Generics
    println!("\n3. Generics:");
    println!("   max_of(10, 20) = {}", max_of(10, 20));
    println!("   max_of(\"rust\", \"java\") = {}", max_of("rust", "java"));
    println!("   largest_in([3,1,4,1,5,9,2]) = {}", largest_in(&[3,1,4,1,5,9,2]));
    let pair = Pair::new(42, 99);
    println!("   Pair({}, {}).larger() = {}", pair.first, pair.second, pair.larger());

    // Composition
    println!("\n4. Composition (has-a):");
    let car = Car { model: "Tesla S".into(), engine: Engine { horsepower: 670 } };
    println!("   {}", car.start());

    // Operator overloading
    println!("\n5. Operator overloading:");
    let v1 = Vector2D { x: 1.0, y: 2.0 };
    let v2 = Vector2D { x: 3.0, y: 4.0 };
    println!("   {} + {} = {}", v1, v2, v1 + v2);
}
