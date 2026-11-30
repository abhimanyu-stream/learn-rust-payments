// Java: ExceptionHandling.java, ExceptionpPropagationCheckedExceptionHandling.java,
//       AvoidNullPointerExceptionByOptional.java, InterviewMindTestException.java
// Rust: idiomatic error handling — Result<T,E>, custom errors, ? operator,
//       From trait for error coercion, Option as null-safety, thiserror-style custom errors.

use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

// ---------- 1. Custom Error type (like custom checked exceptions) ----------
#[derive(Debug)]
enum AppError {
    ParseError(ParseIntError),
    ValidationError(String),
    NotFound(String),
    IoError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::ParseError(e)       => write!(f, "parse error: {}", e),
            AppError::ValidationError(m)  => write!(f, "validation error: {}", m),
            AppError::NotFound(m)         => write!(f, "not found: {}", m),
            AppError::IoError(m)          => write!(f, "io error: {}", m),
        }
    }
}

// From<ParseIntError> allows the ? operator to auto-convert
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::ParseError(e)
    }
}

// ---------- 2. Function that uses ? (like Java throws) ----------
fn parse_positive(s: &str) -> Result<u32, AppError> {
    let n = i32::from_str(s)?;    // ? converts ParseIntError -> AppError
    if n <= 0 {
        return Err(AppError::ValidationError(format!("{} is not positive", n)));
    }
    Ok(n as u32)
}

// ---------- 3. Error propagation chain ----------
fn divide(a: f64, b: f64) -> Result<f64, AppError> {
    if b == 0.0 {
        return Err(AppError::ValidationError("division by zero".into()));
    }
    Ok(a / b)
}

fn calculate(input: &str) -> Result<f64, AppError> {
    let n = parse_positive(input)?;   // propagates up
    divide(100.0, n as f64)           // propagates up
}

// ---------- 4. Option as null-safety ----------
fn find_user(id: u32) -> Option<String> {
    let db = [(1, "Alice"), (2, "Bob"), (3, "Carol")];
    db.iter().find(|&&(uid, _)| uid == id).map(|(_, name)| name.to_string())
}

fn greet_user(id: u32) -> String {
    // Option::map / unwrap_or_else  (like Java Optional.map / orElse)
    find_user(id)
        .map(|name| format!("Hello, {}!", name))
        .unwrap_or_else(|| "Guest user".to_string())
}

// ---------- 5. Chaining multiple Results ----------
fn process_pipeline(raw: &str) -> Result<String, AppError> {
    let n = parse_positive(raw)?;
    if n > 1000 {
        return Err(AppError::ValidationError("exceeds limit 1000".into()));
    }
    let result = divide(10000.0, n as f64)?;
    Ok(format!("10000 / {} = {:.2}", n, result))
}

fn main() {
    // parse_positive
    println!("1. parse_positive:");
    for s in ["42", "-5", "abc", "0"] {
        match parse_positive(s) {
            Ok(n)  => println!("   {:?} -> Ok({})", s, n),
            Err(e) => println!("   {:?} -> Err({})", s, e),
        }
    }

    // calculate chain
    println!("\n2. calculate (propagation chain):");
    for s in ["5", "-1", "0", "boom"] {
        match calculate(s) {
            Ok(v)  => println!("   {:?} -> Ok({:.2})", s, v),
            Err(e) => println!("   {:?} -> Err({})", s, e),
        }
    }

    // Option / Optional
    println!("\n3. Option as null-safety:");
    for id in [1, 2, 99] {
        println!("   find_user({}) -> {:?}", id, find_user(id));
        println!("   greet_user({}) -> {}", id, greet_user(id));
    }

    // pipeline
    println!("\n4. process_pipeline:");
    for s in ["25", "2000", "abc", "0"] {
        match process_pipeline(s) {
            Ok(msg) => println!("   {:?} -> {}", s, msg),
            Err(e)  => println!("   {:?} -> Err({})", s, e),
        }
    }

    // Result combinators
    println!("\n5. Result combinators:");
    let doubled: Vec<Result<u32, AppError>> = ["10", "bad", "20"]
        .iter()
        .map(|s| parse_positive(s).map(|n| n * 2))
        .collect();
    for r in doubled { println!("   {:?}", r); }
}
