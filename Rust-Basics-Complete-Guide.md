# Rust Basics: Complete Guide for Java Developers

> **Target Audience**: Java developers with 8+ years of experience transitioning to Rust
> 
> **Goal**: Understand Rust through Java comparisons, not just syntax translation

---

## Table of Contents

1. [Mental Model Shift: Java → Rust](#1-mental-model-shift-java--rust)
2. [Primitive / Scalar Types](#2-primitive--scalar-types)
3. [String Types (Critical ⚠️)](#3-string-types-critical-️)
4. [Compound Types](#4-compound-types)
5. [Struct vs Class](#5-struct-vs-class)
6. [Enum (Super Powerful)](#6-enum-super-powerful)
7. [Option (Null Replacement)](#7-option-null-replacement)
8. [Result (Error Handling)](#8-result-error-handling)
9. [Collections](#9-collections)
10. [Ownership (Core Concept)](#10-ownership-core-concept)
11. [Borrowing](#11-borrowing)
12. [Lifetimes (Advanced)](#12-lifetimes-advanced)
13. [Interior Mutability (RefCell, Cell)](#13-interior-mutability-refcell-cell)
14. [Smart Pointers](#14-smart-pointers)
15. [Concurrency Types](#15-concurrency-types)
16. [Trait Objects (Polymorphism)](#16-trait-objects-polymorphism)
17. [Function Types & Closures](#17-function-types--closures)
18. [Slices](#18-slices)
19. [Unit Type & Never Type](#19-unit-type--never-type)
20. [Type Aliases & Generics](#20-type-aliases--generics)
21. [Practice Exercises](#21-practice-exercises)

---

## 1. Mental Model Shift: Java → Rust

### The Core Difference

| Concept | Java | Rust |
|---------|------|------|
| **Memory Management** | Garbage Collector | Ownership System |
| **Null Safety** | NullPointerException at runtime | No null, Option<T> at compile time |
| **Thread Safety** | Synchronized blocks, volatile | Compile-time data race prevention |
| **Inheritance** | Class hierarchy | Composition + Traits |
| **Error Handling** | Exceptions (checked/unchecked) | Result<T, E> (explicit) |

### 🔥 The Question Rust Always Asks

**Java**: "Who owns this object?" → **Unclear** (GC figures it out)

**Rust**: "Who owns this value right now?" → **Always clear** (compiler enforces it)

---

## 2. Primitive / Scalar Types

### What It Is

Basic values stored directly on the stack (no objects, no heap by default).

### Rust vs Java Mindset

**Java**: Hides size details
```java
int x = 10;      // What size? Platform dependent
long y = 20L;    // 64-bit
```

**Rust**: Forces explicit clarity
```rust
let x: i32 = 10;  // Signed 32-bit integer
let y: i64 = 20;  // Signed 64-bit integer
let z: u32 = 30;  // Unsigned 32-bit integer
```

### Complete Type Reference

```rust
// Integers (Signed)
let a: i8 = -128;          // -128 to 127
let b: i16 = -32_768;      // -32,768 to 32,767
let c: i32 = -2_147_483_648; // Default integer type
let d: i64 = -9_223_372_036_854_775_808;
let e: i128 = 0;           // Very large numbers

// Integers (Unsigned)
let f: u8 = 255;           // 0 to 255
let g: u16 = 65_535;       // 0 to 65,535
let h: u32 = 4_294_967_295;
let i: u64 = 0;
let j: u128 = 0;

// Architecture-dependent
let k: isize = 100;        // Pointer-sized signed
let l: usize = 200;        // Pointer-sized unsigned (used for indexing)

// Floating Point
let pi: f32 = 3.14;        // 32-bit float
let e: f64 = 2.718;        // 64-bit float (default)

// Boolean
let is_valid: bool = true;
let is_false: bool = false;

// Character (Unicode Scalar Value)
let letter: char = 'A';
let emoji: char = '🦀';
let chinese: char = '中';
```

### Key Differences from Java

| Feature | Java | Rust |
|---------|------|------|
| **Default int** | `int` (32-bit) | `i32` |
| **Overflow** | Wraps in release mode | Panics in debug, wraps in release |
| **Char size** | 16-bit (UTF-16) | 32-bit (Unicode) |
| **Underscore in numbers** | Java 7+ supports | Always supported |

### Why Rust Is Explicit

👉 **Prevents hidden bugs**: No platform-dependent surprises  
👉 **No implicit conversions**: Catches overflow/underflow issues  
👉 **Zero-cost abstractions**: Compiler knows exact sizes

---

## 3. String Types (Critical ⚠️)

### The Problem Java Hides

In Java:
```java
String s1 = "hello";           // String pool
String s2 = new String("hello"); // Heap
// You rarely think about it
```

In Rust: **You must understand the difference**

### Two Types You Must Know

#### 1. `String` - Owned, Heap-Allocated

```rust
let s1: String = String::from("hello");
let mut s2: String = String::from("world");

// You can modify owned strings
s2.push_str(" and rust");
println!("{}", s2); // "world and rust"
```

**Think of it as**: Java's `StringBuilder` but safer

#### 2. `&str` - Borrowed, String Slice

```rust
let s1: &str = "hello";              // Hardcoded in binary (static)
let s2: String = String::from("world");
let s3: &str = &s2;                  // Borrowed slice from String

// Cannot modify &str
// s1.push_str("!"); // ❌ ERROR: cannot mutate
```

**Think of it as**: Java's `String` but immutable reference

### When to Use Which

| Use Case | Type | Example |
|----------|------|---------|
| **String literals** | `&str` | `let name = "John";` |
| **Function parameters (read-only)** | `&str` | `fn greet(name: &str)` |
| **Building/modifying strings** | `String` | `s.push_str("!")` |
| **Return owned string** | `String` | `fn get_name() -> String` |

### Conversion Between Types

```rust
// &str → String
let s1: &str = "hello";
let s2: String = s1.to_string();
let s3: String = String::from(s1);

// String → &str
let s4: String = String::from("world");
let s5: &str = &s4;
let s6: &str = s4.as_str();
```

### Why This Matters

👉 **Memory efficiency**: Avoids unnecessary copying  
👉 **Core of ownership**: Owned vs borrowed distinction  
👉 **Performance**: String slicing is zero-cost

### Java vs Rust String Comparison

```java
// Java
String s1 = "hello";
String s2 = s1;           // Both point to same object
s2 = s2 + " world";       // Creates NEW object, s1 unchanged
```

```rust
// Rust
let s1 = String::from("hello");
let s2 = s1;              // s1 is MOVED, now invalid! ❌
// println!("{}", s1);    // ERROR: value moved

// Correct approach
let s1 = String::from("hello");
let s2 = s1.clone();      // Explicit deep copy
println!("{} {}", s1, s2); // ✅ Both valid
```

---

## 4. Compound Types

### What It Is

Types that combine multiple values together.

### Arrays (Fixed Size)

```rust
// Java equivalent: int[] arr = new int[3];
let arr: [i32; 3] = [1, 2, 3];        // Type: [i32; 3]
let arr2 = [0; 5];                     // [0, 0, 0, 0, 0]

// Accessing elements
println!("{}", arr[0]);                // 1

// Size is part of the type!
// [i32; 3] ≠ [i32; 4]
```

**Key Point**: Arrays have **fixed size known at compile time**

### Vectors (Dynamic Size)

```rust
// Java equivalent: ArrayList<Integer>
let mut vec: Vec<i32> = Vec::new();
vec.push(1);
vec.push(2);
vec.push(3);

// Or use the vec! macro
let vec2 = vec![1, 2, 3];

// Common operations
vec.pop();                     // Remove last element
vec.len();                     // Get length
vec.get(0);                    // Safe access (returns Option)
vec[0];                        // Direct access (panics if out of bounds)
```

### Tuples (Heterogeneous)

```rust
// Java equivalent: Custom class or Object[]
let tup: (i32, f64, &str) = (10, 20.5, "hello");

// Accessing by index
let x = tup.0;  // 10
let y = tup.1;  // 20.5
let z = tup.2;  // "hello"

// Destructuring
let (a, b, c) = tup;
println!("{}, {}, {}", a, b, c);

// Unit type (empty tuple)
let unit: () = ();
```

### Summary Table

| Type | Size | Use Case | Java Equivalent |
|------|------|----------|-----------------|
| `[T; N]` | Fixed | Stack arrays | `int[]` (fixed size) |
| `Vec<T>` | Dynamic | Growable lists | `ArrayList<T>` |
| `(T1, T2, ...)` | Fixed | Multiple different types | Custom class |

---

## 5. Struct vs Class

### Java Class

```java
public class User {
    private String name;
    private int age;
    
    public User(String name, int age) {
        this.name = name;
        this.age = age;
    }
    
    public void greet() {
        System.out.println("Hello, " + name);
    }
    
    public String getName() {
        return name;
    }
}
```

### Rust Struct

```rust
// 1. Define the data structure
struct User {
    name: String,
    age: u32,
}

// 2. Implement methods separately
impl User {
    // Associated function (like Java static method)
    fn new(name: String, age: u32) -> User {
        User { name, age }
    }
    
    // Instance method (takes &self)
    fn greet(&self) {
        println!("Hello, {}", self.name);
    }
    
    // Mutable instance method
    fn have_birthday(&mut self) {
        self.age += 1;
    }
    
    // Consuming method (takes self)
    fn consume(self) -> String {
        self.name // Ownership transferred
    }
}

// Usage
fn main() {
    let mut user = User::new(String::from("Alice"), 30);
    user.greet();
    user.have_birthday();
}
```

### Key Differences

| Feature | Java | Rust |
|---------|------|------|
| **Inheritance** | Supported | ❌ Not supported |
| **Data + Methods** | Combined in class | Separated (struct + impl) |
| **Constructor** | Constructor method | Associated function (new by convention) |
| **this** | `this` | `self`, `&self`, `&mut self` |
| **Encapsulation** | public/private | pub keyword (private by default) |

### Three Types of Self

```rust
impl User {
    // 1. Immutable borrow (most common)
    fn get_name(&self) -> &String {
        &self.name
    }
    
    // 2. Mutable borrow
    fn set_name(&mut self, name: String) {
        self.name = name;
    }
    
    // 3. Take ownership (consuming)
    fn into_name(self) -> String {
        self.name
    }
}
```

### Different Struct Types

```rust
// Classic struct
struct Point {
    x: f64,
    y: f64,
}

// Tuple struct (unnamed fields)
struct Color(u8, u8, u8);
let red = Color(255, 0, 0);
println!("Red value: {}", red.0);

// Unit struct (no fields)
struct Marker;
```

### Why Rust Does This

👉 **Composition over inheritance**: More flexible design  
👉 **Clearer ownership semantics**: Explicit about data movement  
👉 **No hidden state**: All fields visible in definition

---

## 6. Enum (Super Powerful)

### Java Enum (Limited)

```java
public enum Status {
    SUCCESS,
    ERROR,
    PENDING
}

Status s = Status.SUCCESS;
```

### Rust Enum (Can Hold Data!)

```rust
// Simple enum (like Java)
enum Status {
    Success,
    Error,
    Pending,
}

// Enum with associated data (powerful!)
enum Message {
    Quit,                       // No data
    Move { x: i32, y: i32 },   // Struct-like
    Write(String),              // Tuple-like
    ChangeColor(u8, u8, u8),   // Multiple values
}

// Usage
let msg1 = Message::Quit;
let msg2 = Message::Move { x: 10, y: 20 };
let msg3 = Message::Write(String::from("Hello"));
let msg4 = Message::ChangeColor(255, 0, 0);
```

### Pattern Matching (Critical!)

```rust
fn process_message(msg: Message) {
    match msg {
        Message::Quit => {
            println!("Quit message received");
        }
        Message::Move { x, y } => {
            println!("Move to x: {}, y: {}", x, y);
        }
        Message::Write(text) => {
            println!("Text message: {}", text);
        }
        Message::ChangeColor(r, g, b) => {
            println!("Change color to RGB({}, {}, {})", r, g, b);
        }
    }
}
```

### Why Rust Enums Are Powerful

👉 **Combines**: Java enum + union + sealed class  
👉 **Type-safe**: Compiler ensures you handle all cases  
👉 **Zero overhead**: No vtable, just a tag + data

### Implementing Methods on Enums

```rust
enum Message {
    Text(String),
    Number(i32),
}

impl Message {
    fn display(&self) {
        match self {
            Message::Text(s) => println!("Text: {}", s),
            Message::Number(n) => println!("Number: {}", n),
        }
    }
}

let msg = Message::Text(String::from("Hello"));
msg.display();
```

---

## 7. Option (Null Replacement)

### The Billion Dollar Mistake (Java)

```java
String name = null;
System.out.println(name.length()); // NullPointerException 💥
```

### Rust's Solution: Option<T>

```rust
// Definition in standard library
enum Option<T> {
    Some(T),
    None,
}

// Usage
let some_number: Option<i32> = Some(5);
let no_number: Option<i32> = None;

// Cannot directly use the value!
// println!("{}", some_number + 10); // ❌ ERROR
```

### How to Use Option

#### 1. Pattern Matching (Explicit)

```rust
let x: Option<i32> = Some(10);

match x {
    Some(value) => println!("Value is: {}", value),
    None => println!("No value"),
}
```

#### 2. if let (Shorthand)

```rust
let x: Option<i32> = Some(10);

if let Some(value) = x {
    println!("Value is: {}", value);
} else {
    println!("No value");
}
```

#### 3. Methods on Option

```rust
let x: Option<i32> = Some(10);

// unwrap (panics if None) - use carefully!
let val = x.unwrap();

// unwrap_or (provide default)
let val = x.unwrap_or(0);

// unwrap_or_else (compute default)
let val = x.unwrap_or_else(|| {
    println!("Computing default");
    0
});

// is_some / is_none
if x.is_some() {
    println!("Has value");
}

// map (transform if Some)
let doubled = x.map(|v| v * 2); // Some(20)

// and_then (chain operations)
let result = x.and_then(|v| Some(v * 2));
```

### Java vs Rust Null Handling

```java
// Java (pre-Optional)
public String getName(User user) {
    if (user != null && user.getName() != null) {
        return user.getName();
    }
    return "Unknown";
}

// Java (with Optional)
public String getName(Optional<User> user) {
    return user.map(User::getName)
               .orElse("Unknown");
}
```

```rust
// Rust
fn get_name(user: Option<User>) -> String {
    user.map(|u| u.name)
        .unwrap_or_else(|| String::from("Unknown"))
}
```

### Why Option Is Better

👉 **Compile-time safety**: Cannot forget to check  
👉 **Explicit**: Clear when value might not exist  
👉 **No runtime overhead**: Zero-cost abstraction

---

## 8. Result (Error Handling)

### Java Exception Model

```java
public int divide(int a, int b) throws ArithmeticException {
    if (b == 0) {
        throw new ArithmeticException("Division by zero");
    }
    return a / b;
}

try {
    int result = divide(10, 0);
} catch (ArithmeticException e) {
    System.err.println("Error: " + e.getMessage());
}
```

### Rust Result<T, E>

```rust
// Definition in standard library
enum Result<T, E> {
    Ok(T),
    Err(E),
}

// Usage
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

// Calling
let result = divide(10, 2);
match result {
    Ok(value) => println!("Result: {}", value),
    Err(e) => println!("Error: {}", e),
}
```

### The ? Operator (Error Propagation)

```rust
fn read_and_parse() -> Result<i32, String> {
    let content = read_file()?;  // If Err, return early
    let number = parse_number(&content)?;
    Ok(number * 2)
}

// Equivalent to:
fn read_and_parse_verbose() -> Result<i32, String> {
    let content = match read_file() {
        Ok(c) => c,
        Err(e) => return Err(e),
    };
    
    let number = match parse_number(&content) {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    
    Ok(number * 2)
}
```

### Common Result Methods

```rust
let result: Result<i32, String> = Ok(10);

// unwrap (panics on Err)
let val = result.unwrap();

// expect (panics with custom message)
let val = result.expect("Should have a value");

// unwrap_or (default value)
let val = result.unwrap_or(0);

// is_ok / is_err
if result.is_ok() {
    println!("Success!");
}

// map / map_err
let doubled = result.map(|v| v * 2);
let new_err = result.map_err(|e| format!("Error: {}", e));
```

### Custom Error Types

```rust
#[derive(Debug)]
enum MathError {
    DivisionByZero,
    NegativeNumber,
}

fn sqrt(n: f64) -> Result<f64, MathError> {
    if n < 0.0 {
        Err(MathError::NegativeNumber)
    } else {
        Ok(n.sqrt())
    }
}
```

### Why Result Is Better Than Exceptions

👉 **Explicit in signature**: Function signature shows it can fail  
👉 **No hidden control flow**: No surprise jumps  
👉 **Composable**: Easy to chain operations with ? operator  
👉 **Type-safe**: Compiler ensures you handle errors

---

## 9. Collections

### Vec<T> (Dynamic Array)

```rust
// Java: ArrayList<Integer>
let mut vec: Vec<i32> = Vec::new();
vec.push(1);
vec.push(2);
vec.push(3);

// Or use macro
let mut vec = vec![1, 2, 3];

// Common operations
vec.pop();                    // Remove last: Some(3)
vec.len();                    // Length: 2
vec.is_empty();              // false
vec.contains(&1);            // true
vec.insert(1, 10);           // Insert at index
vec.remove(1);               // Remove at index

// Iteration
for num in &vec {
    println!("{}", num);
}

// Mutable iteration
for num in &mut vec {
    *num *= 2;
}

// Consuming iteration
for num in vec {
    println!("{}", num);
}
// vec is now invalid! ❌
```

### HashMap<K, V>

```rust
use std::collections::HashMap;

// Java: HashMap<String, Integer>
let mut scores: HashMap<String, i32> = HashMap::new();

// Insert
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Red"), 50);

// Get (returns Option)
let score = scores.get("Blue");
match score {
    Some(s) => println!("Score: {}", s),
    None => println!("No score"),
}

// Or with if let
if let Some(score) = scores.get("Blue") {
    println!("Blue team: {}", score);
}

// Update
scores.insert(String::from("Blue"), 25); // Overwrites

// Insert if not exists
scores.entry(String::from("Yellow")).or_insert(50);

// Update based on old value
let count = scores.entry(String::from("Blue")).or_insert(0);
*count += 10;

// Iteration
for (key, value) in &scores {
    println!("{}: {}", key, value);
}
```

### HashSet<T>

```rust
use std::collections::HashSet;

let mut set: HashSet<i32> = HashSet::new();

set.insert(1);
set.insert(2);
set.insert(2); // Ignored (already exists)

set.contains(&1); // true
set.remove(&1);
set.len();

// Set operations
let a: HashSet<_> = [1, 2, 3].iter().cloned().collect();
let b: HashSet<_> = [2, 3, 4].iter().cloned().collect();

let union: HashSet<_> = a.union(&b).cloned().collect();
let intersection: HashSet<_> = a.intersection(&b).cloned().collect();
let difference: HashSet<_> = a.difference(&b).cloned().collect();
```

### Comparison with Java

| Rust | Java | Notes |
|------|------|-------|
| `Vec<T>` | `ArrayList<T>` | Growable array |
| `HashMap<K, V>` | `HashMap<K, V>` | Hash table |
| `HashSet<T>` | `HashSet<T>` | Unique elements |
| `BTreeMap<K, V>` | `TreeMap<K, V>` | Sorted map |
| `VecDeque<T>` | `ArrayDeque<T>` | Double-ended queue |

---

## 10. Ownership (Core Concept)

### The Problem Rust Solves

**In languages with GC (Java)**:
- Who owns this object? → Unclear
- When is it freed? → GC decides
- Memory leaks possible? → Yes (holding references)
- Thread safety? → Manual synchronization

**In Rust**:
- Who owns this value? → Always clear
- When is it freed? → When owner goes out of scope
- Memory leaks? → Nearly impossible
- Thread safety? → Compiler enforced

### The Three Rules (Memorize These!)

1. **Each value has ONE owner** (a variable)
2. **When owner goes out of scope → value is dropped** (freed)
3. **Ownership can be moved** (transferred)

### Ownership in Action

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;                      // Ownership moved from s1 to s2
    
    // println!("{}", s1);            // ❌ ERROR: s1 is no longer valid
    println!("{}", s2);               // ✅ OK: s2 owns the value
}
```

### Why This Happens

```rust
// Behind the scenes:
// Stack:
//   s1: ptr, len, cap  →  [ptr is invalid after move]
//   s2: ptr, len, cap  →  [points to heap data]
//
// Heap:
//   "hello"
```

### Copy vs Move

#### Types That Copy (Implement Copy Trait)

```rust
let x = 5;
let y = x;            // Copied, both valid
println!("{} {}", x, y); // ✅ Works

// Types that implement Copy:
// - All integers: i32, u64, etc.
// - All floats: f32, f64
// - bool
// - char
// - Tuples of Copy types: (i32, i32)
```

**Why**: These types are small and stored entirely on the stack

#### Types That Move (Don't Implement Copy)

```rust
let s1 = String::from("hello");
let s2 = s1;          // Moved, s1 invalid
// println!("{}", s1); // ❌ ERROR

// Types that move:
// - String
// - Vec<T>
// - HashMap<K, V>
// - Any custom type with heap data
```

**Why**: Would be expensive to copy, and might have ownership semantics

### Explicit Cloning

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // Deep copy
println!("{} {}", s1, s2); // ✅ Both valid
```

### Ownership and Functions

```rust
fn take_ownership(s: String) {
    println!("{}", s);
} // s is dropped here

fn main() {
    let s = String::from("hello");
    take_ownership(s);
    // println!("{}", s); // ❌ ERROR: s was moved
}
```

```rust
fn give_ownership() -> String {
    let s = String::from("hello");
    s // Ownership transferred to caller
}

fn main() {
    let s = give_ownership();
    println!("{}", s); // ✅ OK
}
```

```rust
fn takes_and_gives_back(s: String) -> String {
    s // Ownership in, then back out
}

fn main() {
    let s1 = String::from("hello");
    let s2 = takes_and_gives_back(s1);
    // s1 invalid, s2 valid
}
```

---

## 11. Borrowing

### The Problem

Moving ownership for every function call is annoying:

```rust
fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length) // Have to return it back!
}

let s1 = String::from("hello");
let (s2, len) = calculate_length(s1);
```

### The Solution: Borrowing

```rust
fn calculate_length(s: &String) -> usize {
    s.len()
} // s goes out of scope but doesn't drop (it's borrowed)

let s1 = String::from("hello");
let len = calculate_length(&s1); // Borrow s1
println!("{} has length {}", s1, len); // s1 still valid!
```

### Two Types of Borrowing

#### 1. Immutable Borrow (&T)

```rust
let s = String::from("hello");

let r1 = &s; // ✅ OK
let r2 = &s; // ✅ OK
let r3 = &s; // ✅ OK - many immutable borrows allowed

println!("{} {} {}", r1, r2, r3);
```

**Rules**:
- Can have **many** immutable references
- Cannot modify through them

#### 2. Mutable Borrow (&mut T)

```rust
let mut s = String::from("hello");

let r = &mut s; // ✅ OK - one mutable borrow
r.push_str(" world");

println!("{}", r);
```

**Rules**:
- Can have **only ONE** mutable reference
- Cannot have any immutable references at the same time

### The Golden Rule (Memorize!)

```
At any given time, you can have EITHER:
- One mutable reference (&mut T)
  OR
- Any number of immutable references (&T)

NEVER both at the same time!
```

### Why This Rule Exists

**Prevents data races at compile time!**

```rust
let mut s = String::from("hello");

let r1 = &s;     // ✅ Immutable borrow
let r2 = &s;     // ✅ Another immutable borrow
let r3 = &mut s; // ❌ ERROR: cannot borrow as mutable

println!("{} {}", r1, r2);
```

If this were allowed:
1. Thread 1 reads via `r1`
2. Thread 2 modifies via `r3`
3. Thread 1's data is now invalid → crash! 💥

### Borrowing Scope Rules

```rust
let mut s = String::from("hello");

let r1 = &s;
let r2 = &s;
println!("{} {}", r1, r2);
// r1 and r2 are no longer used after this point

let r3 = &mut s; // ✅ OK: r1 and r2 out of scope
println!("{}", r3);
```

**Key insight**: Rust is smart about scopes (Non-Lexical Lifetimes)

### Dangling References (Prevented!)

```rust
fn dangle() -> &String {        // ❌ ERROR
    let s = String::from("hello");
    &s
} // s is dropped, returning invalid reference

// Correct version
fn no_dangle() -> String {      // ✅ OK
    let s = String::from("hello");
    s // Transfer ownership
}
```

### Java vs Rust Borrowing

```java
// Java
public void modify(List<Integer> list) {
    list.add(42); // Modifies original list
}

List<Integer> myList = new ArrayList<>();
modify(myList);        // No indication this modifies
modify(myList);        // Can call multiple times simultaneously
```

```rust
// Rust
fn modify(list: &mut Vec<i32>) {
    list.push(42);
}

let mut my_list = vec![];
modify(&mut my_list);  // Clear: this modifies
// modify(&mut my_list); // Can't have 2 mutable references
```

---

## 12. Lifetimes (Advanced)

### What Lifetimes Really Are

**Not duration. Not a value. Just a constraint.**

Lifetime = "How long is this reference guaranteed to be valid?"

### The Problem Lifetimes Solve

```rust
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

// Compiler asks: "Which input does the output live as long as?"
// Answer: Both! It could be either x or y
```

### Lifetime Annotation Syntax

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

**What `'a` means**:
- "All references must live at least as long as `'a`"
- `x` lives ≥ `'a`
- `y` lives ≥ `'a`
- return value lives ≥ `'a`

### Lifetime Examples

#### Example 1: Works

```rust
fn main() {
    let string1 = String::from("long string");
    let string2 = String::from("xyz");
    
    let result = longest(&string1, &string2);
    println!("Longest: {}", result);
    // ✅ Both string1 and string2 live until end
}
```

#### Example 2: Fails

```rust
fn main() {
    let string1 = String::from("long string");
    let result;
    
    {
        let string2 = String::from("xyz");
        result = longest(&string1, &string2);
    } // string2 dropped here
    
    println!("Longest: {}", result); // ❌ ERROR
}
```

### Lifetime Elision (Why You Don't Always Write Them)

Rust infers lifetimes in common patterns:

```rust
// Pattern 1: One input reference
fn first_word(s: &str) -> &str { ... }
// Compiler infers:
// fn first_word<'a>(s: &'a str) -> &'a str

// Pattern 2: Multiple inputs, &self
impl MyStruct {
    fn get_name(&self, default: &str) -> &str { ... }
    // Compiler infers return lives as long as &self
}
```

### Lifetimes in Structs

```rust
struct User<'a> {
    name: &'a str,
}

fn main() {
    let name = String::from("Alice");
    let user = User { name: &name };
    
    println!("User: {}", user.name);
    // ✅ name lives longer than user
}
```

**Key Point**: Struct cannot outlive the data it references

### Multiple Lifetimes

```rust
fn complex<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x // Only returns x, so only needs 'a
}
```

### The Static Lifetime

```rust
let s: &'static str = "I live for the entire program";
// 'static = lives for entire program duration
```

### When You Need Lifetimes

1. ✅ Multiple input references
2. ✅ Returning references
3. ✅ Structs with references
4. ✅ Complex borrowing patterns

### When You Don't

1. ❌ Single input reference (elided)
2. ❌ No references involved
3. ❌ Owned types (String, Vec, etc.)

---

## 13. Interior Mutability (RefCell, Cell)

### The Problem

Rust's borrowing rules are checked at **compile time**:

```rust
let x = 5;
let y = &mut x; // ❌ ERROR: x is not mutable
```

But sometimes you need:
- Mutation through immutable reference
- Runtime borrowing flexibility

### Enter Interior Mutability

**"Mutate data even through an immutable reference"**

### Cell<T> (For Copy Types)

```rust
use std::cell::Cell;

let x = Cell::new(5);

// Can mutate even though x is not mut!
x.set(10);
println!("{}", x.get()); // 10

x.set(x.get() + 1);
println!("{}", x.get()); // 11
```

**Restrictions**:
- Only works with `Copy` types (i32, bool, etc.)
- Cannot get references, only copies

### RefCell<T> (For Any Type)

```rust
use std::cell::RefCell;

let data = RefCell::new(String::from("hello"));

// Borrow immutably
{
    let borrowed = data.borrow();
    println!("{}", borrowed);
} // borrowed dropped

// Borrow mutably
{
    let mut borrowed = data.borrow_mut();
    borrowed.push_str(" world");
} // borrowed dropped

println!("{}", data.borrow()); // "hello world"
```

### RefCell Rules (Runtime!)

```rust
let data = RefCell::new(5);

let r1 = data.borrow();     // ✅ OK
let r2 = data.borrow();     // ✅ OK - multiple immutable

let r3 = data.borrow_mut(); // 💥 PANIC at runtime!
```

**Key Point**: Same rules as normal borrowing, but checked at **runtime**

### When to Use

| Type | Use Case |
|------|----------|
| `T` | Normal case - compile-time checking |
| `Cell<T>` | Simple interior mutability for Copy types |
| `RefCell<T>` | Interior mutability for complex types |

### Common Pattern: Rc<RefCell<T>>

```rust
use std::rc::Rc;
use std::cell::RefCell;

let data = Rc::new(RefCell::new(vec![1, 2, 3]));

let data1 = Rc::clone(&data); // Shared ownership
let data2 = Rc::clone(&data);

// Both can mutate!
data1.borrow_mut().push(4);
data2.borrow_mut().push(5);

println!("{:?}", data.borrow()); // [1, 2, 3, 4, 5]
```

**This pattern means**:
- Multiple owners (`Rc`)
- Mutable shared data (`RefCell`)
- Single-threaded only

### Java Comparison

```java
// Java
class Counter {
    private int value = 0;
    
    public void increment() {
        value++; // Mutable through "immutable" reference
    }
}

final Counter c = new Counter();
c.increment(); // final doesn't prevent mutation
```

```rust
// Rust equivalent
use std::cell::RefCell;

struct Counter {
    value: RefCell<i32>,
}

impl Counter {
    fn increment(&self) { // &self, not &mut self!
        *self.value.borrow_mut() += 1;
    }
}

let c = Counter { value: RefCell::new(0) };
c.increment();
```

---

## 14. Smart Pointers

### What Is a Smart Pointer?

A type that:
1. **Owns data** (like a regular pointer)
2. **Has metadata** (size, reference count, etc.)
3. **Implements Deref and Drop traits**

### Box<T> - Heap Allocation

```rust
// Allocate on heap instead of stack
let b = Box::new(5);
println!("{}", b); // 5

// Use case 1: Large data
let large_array = Box::new([0; 1000000]);

// Use case 2: Recursive types
enum List {
    Cons(i32, Box<List>),
    Nil,
}

let list = List::Cons(1, 
    Box::new(List::Cons(2,
        Box::new(List::Nil)
    ))
);
```

**Java equivalent**: All objects are already on heap

### Rc<T> - Reference Counted (Single Thread)

```rust
use std::rc::Rc;

let a = Rc::new(5);
let b = Rc::clone(&a); // Increment reference count
let c = Rc::clone(&a);

println!("Count: {}", Rc::strong_count(&a)); // 3

// All point to same data
println!("{} {} {}", a, b, c);

// Automatically dropped when count reaches 0
```

**Key Point**: Multiple owners, immutable data

### Arc<T> - Atomic Reference Counted (Multi-Thread)

```rust
use std::sync::Arc;
use std::thread;

let data = Arc::new(vec![1, 2, 3]);

let data1 = Arc::clone(&data);
let handle = thread::spawn(move || {
    println!("{:?}", data1);
});

handle.join().unwrap();
println!("{:?}", data); // Original still valid
```

**Difference from Rc**:
- `Rc`: Single-threaded, faster
- `Arc`: Multi-threaded, slightly slower (atomic operations)

### Mutex<T> - Mutual Exclusion

```rust
use std::sync::Mutex;

let m = Mutex::new(5);

{
    let mut num = m.lock().unwrap();
    *num = 6;
} // Lock released here

println!("{:?}", m); // Mutex { data: 6 }
```

### The Power Combo: Arc<Mutex<T>>

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    });
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}

println!("Result: {}", *counter.lock().unwrap()); // 10
```

**This pattern means**:
- Multiple threads (`Arc`)
- Shared mutable data (`Mutex`)
- Thread-safe

### Decision Tree

```
Need ownership?
├─ Yes
│  ├─ Single owner? → T
│  ├─ Multiple owners (single thread)? → Rc<T>
│  └─ Multiple owners (multi-thread)? → Arc<T>
└─ No → Use references (&T, &mut T)

Need mutation?
├─ Single thread
│  ├─ Exclusive access? → &mut T
│  └─ Shared mutable? → Rc<RefCell<T>>
└─ Multi-thread
   └─ Shared mutable? → Arc<Mutex<T>>
```

### Summary Table

| Type | Ownership | Mutability | Thread-Safe | Use Case |
|------|-----------|------------|-------------|----------|
| `Box<T>` | Single | Via &mut | No | Heap allocation |
| `Rc<T>` | Multiple | No | No | Shared ownership |
| `Arc<T>` | Multiple | No | Yes | Multi-thread sharing |
| `Mutex<T>` | Single | Yes | Yes | Thread-safe mutation |
| `RefCell<T>` | Single | Yes | No | Interior mutability |
| `Rc<RefCell<T>>` | Multiple | Yes | No | Shared mutable (single thread) |
| `Arc<Mutex<T>>` | Multiple | Yes | Yes | Shared mutable (multi-thread) |

---

## 15. Concurrency Types

### The Problem Java Has

```java
// Java - Runtime data races possible
class Counter {
    private int count = 0;
    
    public void increment() {
        count++; // Not thread-safe! 💥
    }
}
```

### Rust's Solution: Compile-Time Prevention

```rust
use std::thread;

let mut counter = 0;

let handle = thread::spawn(move || {
    counter += 1; // Ownership moved to thread
});

// println!("{}", counter); // ❌ ERROR: moved to thread
handle.join().unwrap();
```

### Thread-Safe Counter (Arc + Mutex)

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    
    let handle = thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    });
    
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}

println!("Result: {}", *counter.lock().unwrap()); // 10
```

### Send and Sync Traits

**Send**: Can transfer ownership between threads
**Sync**: Can share references between threads

```rust
// Types that are Send:
// - Most types (i32, String, Vec, etc.)
// - Arc<T> where T: Send

// Types that are NOT Send:
// - Rc<T> (not thread-safe)

// Types that are Sync:
// - Most types where &T is Send
// - Arc<T>

// Types that are NOT Sync:
// - RefCell<T> (not thread-safe)
// - Cell<T>
```

**Key Point**: Compiler enforces thread safety!

### Channels for Communication

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    let messages = vec![
        String::from("hello"),
        String::from("from"),
        String::from("the"),
        String::from("thread"),
    ];
    
    for msg in messages {
        tx.send(msg).unwrap();
        thread::sleep(Duration::from_millis(100));
    }
});

for received in rx {
    println!("Got: {}", received);
}
```

### Multiple Producers

```rust
let (tx, rx) = mpsc::channel();

let tx1 = tx.clone();
thread::spawn(move || {
    tx1.send(String::from("hi from thread 1")).unwrap();
});

thread::spawn(move || {
    tx.send(String::from("hi from thread 2")).unwrap();
});

for received in rx {
    println!("Got: {}", received);
}
```

---

## 16. Trait Objects (Polymorphism)

### Java Interface

```java
interface Speak {
    void speak();
}

class Dog implements Speak {
    public void speak() {
        System.out.println("Woof!");
    }
}

class Cat implements Speak {
    public void speak() {
        System.out.println("Meow!");
    }
}

void make_speak(Speak animal) {
    animal.speak();
}
```

### Rust Trait

```rust
trait Speak {
    fn speak(&self);
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

impl Speak for Cat {
    fn speak(&self) {
        println!("Meow!");
    }
}
```

### Static Dispatch (Generics)

```rust
fn make_speak<T: Speak>(animal: T) {
    animal.speak();
}

// Compiler generates separate function for each type
// make_speak::<Dog>(dog);  // One version
// make_speak::<Cat>(cat);  // Another version

// Pros: Fast (no runtime overhead)
// Cons: Code bloat (multiple versions)
```

### Dynamic Dispatch (Trait Objects)

```rust
fn make_speak(animal: &dyn Speak) {
    animal.speak();
}

let dog = Dog;
let cat = Cat;

make_speak(&dog); // Woof!
make_speak(&cat); // Meow!

// Pros: Single function, smaller binary
// Cons: Slight runtime overhead (vtable lookup)
```

### Trait Objects in Collections

```rust
let animals: Vec<Box<dyn Speak>> = vec![
    Box::new(Dog),
    Box::new(Cat),
    Box::new(Dog),
];

for animal in animals {
    animal.speak();
}
```

### Object Safety Rules

Not all traits can be trait objects:

```rust
trait Clone {
    fn clone(&self) -> Self; // ❌ Returns Self
}

// Cannot use &dyn Clone
// Reason: Compiler doesn't know size of Self
```

**Rules for object-safe traits**:
1. No associated functions (no `Self` parameter)
2. No generic parameters
3. No return type of `Self`

---

## 17. Function Types & Closures

### Java Lambda

```java
Function<Integer, Integer> add_one = x -> x + 1;
int result = add_one.apply(5); // 6
```

### Rust Closure

```rust
let add_one = |x| x + 1;
let result = add_one(5); // 6

// With type annotations
let add_one: fn(i32) -> i32 = |x: i32| -> i32 { x + 1 };
```

### Closure Types

#### 1. Fn - Immutable Borrow

```rust
let x = 5;
let print_x = || println!("{}", x); // Borrows x

print_x();
print_x(); // Can call multiple times
println!("{}", x); // x still valid
```

#### 2. FnMut - Mutable Borrow

```rust
let mut x = 5;
let mut add_to_x = || {
    x += 1; // Mutably borrows x
    x
};

println!("{}", add_to_x()); // 6
println!("{}", add_to_x()); // 7
println!("{}", x); // ❌ ERROR: still borrowed
```

#### 3. FnOnce - Consumes

```rust
let x = String::from("hello");
let consume_x = || {
    drop(x); // Takes ownership
};

consume_x();
// consume_x(); // ❌ ERROR: x was consumed
```

### Using Closures with Functions

```rust
fn apply<F>(f: F, value: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}

let double = |x| x * 2;
let result = apply(double, 5); // 10
```

### Returning Closures

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

let add_5 = make_adder(5);
println!("{}", add_5(10)); // 15
```

---

## 18. Slices

### What Is a Slice?

**A view into a contiguous sequence - no copying!**

### String Slices

```rust
let s = String::from("hello world");

let hello: &str = &s[0..5];   // "hello"
let world: &str = &s[6..11];  // "world"

// Shorthand
let hello = &s[..5];    // From start
let world = &s[6..];    // To end
let full = &s[..];      // Entire string
```

### Array Slices

```rust
let arr = [1, 2, 3, 4, 5];

let slice: &[i32] = &arr[1..3]; // [2, 3]

for num in slice {
    println!("{}", num);
}
```

### Why Slices Are Powerful

```rust
// Java
String s = "hello world";
String hello = s.substring(0, 5); // Creates NEW string (copy)

// Rust
let s = String::from("hello world");
let hello = &s[0..5]; // Just a reference (no copy)
```

**Zero-cost abstraction**: No runtime overhead

### Common Slice Patterns

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    
    &s[..]
}

let sentence = "hello world";
let word = first_word(sentence);
println!("{}", word); // "hello"
```

---

## 19. Unit Type & Never Type

### Unit Type: ()

**Equivalent of Java's `void`**

```rust
fn do_something() -> () {
    println!("Doing something");
}

// Usually omitted
fn do_something() {
    println!("Doing something");
}

// Unit type is an empty tuple
let unit: () = ();
```

### Never Type: !

**Function that NEVER returns**

```rust
fn crash() -> ! {
    panic!("This program crashes");
}

fn infinite_loop() -> ! {
    loop {
        println!("Forever");
    }
}

// Use in match
let x: i32 = match some_result {
    Ok(val) => val,
    Err(_) => panic!("Error!"), // Returns !, so match type is i32
};
```

---

## 20. Type Aliases & Generics

### Type Aliases

```rust
type UserId = i32;
type Result<T> = std::result::Result<T, std::io::Error>;

fn get_user(id: UserId) -> Result<String> {
    Ok(String::from("Alice"))
}
```

**Java equivalent**:
```java
// No direct equivalent, but similar to:
int UserId;
```

### Generics

```rust
// Generic function
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

// Generic struct
struct Point<T> {
    x: T,
    y: T,
}

let int_point = Point { x: 5, y: 10 };
let float_point = Point { x: 1.0, y: 4.0 };

// Generic enum
enum Option<T> {
    Some(T),
    None,
}

// Generic impl
impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}
```

### Trait Bounds

```rust
// Java: <T extends Comparable>
// Rust: <T: PartialOrd>

fn largest<T: PartialOrd + Clone>(list: &[T]) -> T {
    // Requires PartialOrd AND Clone
    list[0].clone()
}

// Alternative syntax
fn largest<T>(list: &[T]) -> T
where
    T: PartialOrd + Clone,
{
    list[0].clone()
}
```

---

## 21. Practice Exercises

### Exercise 1: Temperature Converter

```rust
// TODO: Implement celsius_to_fahrenheit and fahrenheit_to_celsius

fn celsius_to_fahrenheit(c: f64) -> f64 {
    // Your code here
    0.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    // Your code here
    0.0
}

fn main() {
    println!("32°C = {}°F", celsius_to_fahrenheit(32.0));
    println!("32°F = {}°C", fahrenheit_to_celsius(32.0));
}
```

### Exercise 2: FizzBuzz

```rust
// TODO: Implement FizzBuzz

fn fizzbuzz(n: i32) {
    // Print numbers 1 to n
    // For multiples of 3: print "Fizz"
    // For multiples of 5: print "Buzz"
    // For multiples of both: print "FizzBuzz"
}

fn main() {
    fizzbuzz(100);
}
```

### Exercise 3: Vowel Counter

```rust
// TODO: Count vowels in a string

fn count_vowels(s: &str) -> usize {
    // Your code here
    0
}

fn main() {
    let text = "Hello, World!";
    println!("Vowels: {}", count_vowels(text));
}
```

### Exercise 4: Factorial with Result

```rust
// TODO: Implement factorial that returns Result

fn factorial(n: u64) -> Result<u64, String> {
    // Handle overflow with checked_mul
    // Return Err if overflow occurs
    Ok(1)
}

fn main() {
    match factorial(20) {
        Ok(result) => println!("Factorial: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
```

### Exercise 5: Generic Stack

```rust
// TODO: Implement a generic Stack

struct Stack<T> {
    // Your fields here
}

impl<T> Stack<T> {
    fn new() -> Self {
        todo!()
    }
    
    fn push(&mut self, item: T) {
        todo!()
    }
    
    fn pop(&mut self) -> Option<T> {
        todo!()
    }
    
    fn is_empty(&self) -> bool {
        todo!()
    }
}

fn main() {
    let mut stack = Stack::new();
    stack.push(1);
    stack.push(2);
    println!("{:?}", stack.pop()); // Some(2)
}
```

---

## Final Summary: Key Takeaways for Java Developers

### 1. Memory Management
- **Java**: GC handles everything
- **Rust**: Ownership system - compiler enforces memory safety

### 2. Null Safety
- **Java**: `null` exists, `NullPointerException` at runtime
- **Rust**: No `null`, use `Option<T>` checked at compile time

### 3. Error Handling
- **Java**: Exceptions (checked/unchecked)
- **Rust**: `Result<T, E>` - explicit, composable

### 4. Concurrency
- **Java**: Manual synchronization, runtime data races
- **Rust**: Compile-time data race prevention with Send/Sync

### 5. Inheritance
- **Java**: Class hierarchies
- **Rust**: Composition + Traits

### 6. The Big Shift

| Java Mindset | Rust Mindset |
|--------------|--------------|
| "Objects everywhere" | "Values with clear ownership" |
| "GC will handle it" | "Compiler proves it's safe" |
| "Catch exceptions" | "Handle Result explicitly" |
| "Synchronized blocks" | "Types guarantee thread safety" |
| "Null checks" | "Option forces handling" |

### 7. The One Thing to Remember

**Rust asks one question consistently:**

> **"Who owns this value right now, and for how long?"**

If you understand ownership, borrowing, and lifetimes, everything else becomes clear.

---

## Next Steps

1. **Install Rust**: https://www.rust-lang.org/tools/install
2. **Practice**: Solve the exercises above
3. **Read the Book**: https://doc.rust-lang.org/book/
4. **Build Something**: CLI tool, web API, or system utility
5. **Join Community**: Reddit r/rust, Discord, Rust forums

---

## Quick Reference

### Syntax Cheat Sheet

```rust
// Variables
let x = 5;              // Immutable
let mut y = 10;         // Mutable
const MAX: i32 = 100;   // Constant

// Functions
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon = return
}

// Control Flow
if x > 5 { } else { }
match x {
    1 => println!("One"),
    _ => println!("Other"),
}

// Loops
loop { }
while condition { }
for i in 0..10 { }

// Structs
struct Point { x: i32, y: i32 }
impl Point {
    fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}

// Enums
enum Status { Ok, Error }

// Traits
trait Speak {
    fn speak(&self);
}

// Error Handling
let result: Result<i32, String> = Ok(10);
let maybe: Option<i32> = Some(5);

// Collections
let vec = vec![1, 2, 3];
let map: HashMap<String, i32> = HashMap::new();

// Ownership
let s1 = String::from("hello");
let s2 = s1;  // Move
let s3 = &s2; // Borrow

// Lifetimes
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { x }

// Generics
fn print<T: Display>(value: T) {
    println!("{}", value);
}
```

---

**Remember**: Rust has a steep learning curve, but once it clicks, you'll write safer, faster code with confidence. The compiler is your friend, not your enemy! 🦀
