// Java: Java17Enum.java, Java8Enum.java, Java17Feature.java (sealed classes, records),
//       Java17SwitchCase.java, Java12SwitchCase.java, Java11SwitchCase.java, Java8SwitchCase.java,
//       RecordAndSealed.java, RecordsAndSealed.java
// Rust: enums with data, pattern matching, if-let, while-let, match arms — Rust's enum system
//       is far richer than Java's: variants carry data, pattern matching is exhaustive.

use std::fmt;

// ── 1. Basic enum  ≈  Java enum  ─────────────────────────────────────────────
#[derive(Debug, PartialEq, Clone, Copy)]
enum Day { Mon, Tue, Wed, Thu, Fri, Sat, Sun }

impl Day {
    fn is_weekend(self) -> bool { matches!(self, Day::Sat | Day::Sun) }
    fn label(self) -> &'static str {
        match self {
            Day::Mon => "Monday", Day::Tue => "Tuesday", Day::Wed => "Wednesday",
            Day::Thu => "Thursday", Day::Fri => "Friday",
            Day::Sat => "Saturday", Day::Sun => "Sunday",
        }
    }
}

// ── 2. Enum with associated data  ≈  Java sealed interfaces / records ─────────
#[derive(Debug)]
enum Shape {
    Circle   { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius }           => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height }   => 0.5 * base * height,
        }
    }
}

// ── 3. Enum as state machine (Java17 switch expressions) ──────────────────────
#[derive(Debug, PartialEq)]
enum TrafficLight { Red, Yellow, Green }

impl TrafficLight {
    fn next(&self) -> Self {
        match self {
            TrafficLight::Red    => TrafficLight::Green,
            TrafficLight::Green  => TrafficLight::Yellow,
            TrafficLight::Yellow => TrafficLight::Red,
        }
    }
    fn duration_secs(&self) -> u32 {
        match self {
            TrafficLight::Red    => 60,
            TrafficLight::Yellow => 5,
            TrafficLight::Green  => 45,
        }
    }
}

impl fmt::Display for TrafficLight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self { TrafficLight::Red => "🔴 Red", TrafficLight::Yellow => "🟡 Yellow", TrafficLight::Green => "🟢 Green" };
        write!(f, "{}", s)
    }
}

// ── 4. Option and Result as enums (Java: Optional / checked exceptions) ───────
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { Err("division by zero".into()) } else { Ok(a / b) }
}

fn safe_sqrt(n: f64) -> Option<f64> {
    if n < 0.0 { None } else { Some(n.sqrt()) }
}

// ── 5. Rich pattern matching ─────────────────────────────────────────────────
#[derive(Debug)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

fn eval(e: &Expr) -> f64 {
    match e {
        Expr::Num(n)      => *n,
        Expr::Add(a, b)   => eval(a) + eval(b),
        Expr::Mul(a, b)   => eval(a) * eval(b),
        Expr::Neg(a)      => -eval(a),
    }
}

// ── 6. Struct-like records (Java records) ─────────────────────────────────────
#[derive(Debug, Clone, PartialEq)]
struct Point { x: f64, y: f64 }   // Rust structs are Java records (immutable by default)

impl Point {
    fn new(x: f64, y: f64) -> Self { Point { x, y } }
    fn distance(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Point({}, {})", self.x, self.y) }
}

fn main() {
    println!("1. Basic enum (Day):");
    for d in [Day::Mon, Day::Fri, Day::Sat, Day::Sun] {
        println!("   {} weekend={}", d.label(), d.is_weekend());
    }

    println!("\n2. Enum with data (Shape — sealed interface equivalent):");
    let shapes = vec![
        Shape::Circle { radius: 5.0 },
        Shape::Rectangle { width: 4.0, height: 6.0 },
        Shape::Triangle { base: 3.0, height: 4.0 },
    ];
    for s in &shapes { println!("   {:?} -> area={:.2}", s, s.area()); }

    println!("\n3. Traffic light state machine (Java switch expression):");
    let mut light = TrafficLight::Red;
    for _ in 0..6 {
        println!("   {} ({}s)", light, light.duration_secs());
        light = light.next();
    }

    println!("\n4. Option / Result enum unwrapping:");
    for (a, b) in [(10.0, 2.0), (10.0, 0.0)] {
        match divide(a, b) {
            Ok(v)  => println!("   {}/{} = {}", a, b, v),
            Err(e) => println!("   {}/{} = Err({})", a, b, e),
        }
    }
    for n in [4.0, -1.0, 9.0] {
        match safe_sqrt(n) {
            Some(v) => println!("   sqrt({}) = {:.2}", n, v),
            None    => println!("   sqrt({}) = None (imaginary)", n),
        }
    }

    // if-let, while-let
    let nums = vec![Some(1), None, Some(3), Some(4), None];
    let sum: i32 = nums.iter().filter_map(|x| *x).sum();
    println!("\n   filter_map Some values sum: {}", sum);

    println!("\n5. Recursive expression evaluator (AST):");
    // (2 + 3) * -(4)
    let expr = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(2.0)), Box::new(Expr::Num(3.0)))),
        Box::new(Expr::Neg(Box::new(Expr::Num(4.0)))),
    );
    println!("   (2+3) * -(4) = {}", eval(&expr));

    println!("\n6. Record equivalent (struct):");
    let p1 = Point::new(0.0, 0.0);
    let p2 = Point::new(3.0, 4.0);
    println!("   {} distance to {} = {:.2}", p1, p2, p1.distance(&p2));
    // destructuring
    let Point { x, y } = p2;
    println!("   destructured: x={}, y={}", x, y);
}
