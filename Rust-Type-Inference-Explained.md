# Rust Type Inference: Understanding `_` (Underscore)

## What is `_`?

The underscore `_` in Rust is a **type inference placeholder** that tells the compiler: *"I know a type is needed here, but you can figure it out from the context."*

---

## Example 1: Your Code - `Vec<_>`

```rust
use std::collections::HashMap;

fn sort_map_multi_field(map: &HashMap<String, i32>) -> Vec<(&String, &i32)> {
    let mut entries: Vec<_> = map.iter().collect();
    //                  ^^^
    //                  Type inference placeholder
    entries.sort_by(|a, b| {
        match b.1.cmp(a.1) {
            std::cmp::Ordering::Equal => a.0.cmp(b.0),
            other => other,
        }
    });
    entries
}
```

### How the compiler figures it out:

1. **Look at the source:**
   ```rust
   map.iter()  // Returns Iterator<Item = (&String, &i32)>
   ```

2. **Look at `.collect()`:**
   ```rust
   .collect()  // Can collect into many types: Vec, HashSet, etc.
   ```

3. **Look at the return type:**
   ```rust
   -> Vec<(&String, &i32)>  // Aha! It must be Vec<(&String, &i32)>
   ```

4. **Inference complete!**
   ```rust
   Vec<_> becomes Vec<(&String, &i32)>
   ```

---

## Without Type Inference (Verbose)

You could write it explicitly:

```rust
let mut entries: Vec<(&String, &i32)> = map.iter().collect();
//                   ^^^^^^^^^^^^^^^^^^
//                   Full type specified
```

Both are equivalent! The `_` version is shorter and more idiomatic when the type is obvious.

---

## More Examples of `_` in Action

### Example 2: In Function Parameters

```rust
// The compiler knows `_` here is `i32` from context
fn process_numbers(nums: Vec<_>) -> i32 {
    // ❌ This won't work! Not enough context
    // The compiler needs to know the type at function signature
}

// ✅ This works - inference only works inside function bodies
fn process_numbers(nums: &[i32]) -> i32 {
    let doubled: Vec<_> = nums.iter().map(|x| x * 2).collect();
    //           ^^^^^^
    //           Compiler infers Vec<i32>
    doubled.iter().sum()
}
```

### Example 3: Turbofish Operator `::<_>`

```rust
use std::collections::HashMap;

fn main() {
    let map: HashMap<_, _> = [("a", 1), ("b", 2)].into_iter().collect();
    //              ^^^^^^
    //              Both key and value types inferred: HashMap<&str, i32>
    
    // With turbofish
    let map = [("a", 1), ("b", 2)]
        .into_iter()
        .collect::<HashMap<_, _>>();
    //                     ^^^^^^
    //                     Infers HashMap<&str, i32>
}
```

### Example 4: Partial Type Inference

```rust
use std::collections::HashMap;

fn main() {
    // Specify container, infer contents
    let numbers: Vec<_> = (0..10).collect();
    //           ^^^^^^
    //           Infers Vec<i32> from range type
    
    // Specify key type, infer value type
    let scores: HashMap<String, _> = 
        vec![("Alice".to_string(), 95)]
            .into_iter()
            .collect();
    //  Infers HashMap<String, i32>
}
```

### Example 5: In Match Arms

```rust
fn parse_number(s: &str) -> Option<i32> {
    match s.parse() {
        Ok(n) => Some(n),
        Err(_) => None,
        //  ^
        //  Ignores the error value (don't care about type)
    }
}
```

---

## When Can You Use `_`?

### ✅ **Works (Local Variables):**

```rust
let numbers: Vec<_> = vec![1, 2, 3].iter().map(|x| x * 2).collect();
//           ^^^^^^
//           Compiler can infer Vec<i32>

let result: Result<_, String> = Ok(42);
//                 ^
//                 Infers Result<i32, String>
```

### ❌ **Doesn't Work (Function Signatures):**

```rust
// ❌ Error: can't infer type
fn process(data: Vec<_>) -> Vec<_> {
//                   ^          ^
//                   Not allowed in function signatures
    data
}

// ✅ Correct: be explicit in public APIs
fn process<T>(data: Vec<T>) -> Vec<T> {
    data
}
```

### ✅ **Works (Generic Bounds):**

```rust
fn sum_all<T: std::iter::Sum<_>>(items: Vec<T>) -> T {
    //                        ^
    //                        Infers the item type
    items.into_iter().sum()
}
```

---

## Real-World Examples

### Example 6: Parsing with Inference

```rust
fn main() {
    // The : i32 tells the compiler what to parse into
    let number: i32 = "42".parse().unwrap();
    
    // Or with turbofish
    let number = "42".parse::<i32>().unwrap();
    
    // Or with collect
    let numbers: Vec<_> = vec!["1", "2", "3"]
        .iter()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();
    //  Infers Vec<i32>
}
```

### Example 7: Complex Nested Types

```rust
use std::collections::HashMap;

fn main() {
    let data = vec![
        ("Alice", vec![90, 85, 92]),
        ("Bob", vec![78, 82, 88]),
    ];
    
    // Let compiler infer the complex type
    let grades: HashMap<_, _> = data.into_iter().collect();
    //                  ^^^^^^
    //                  Infers HashMap<&str, Vec<i32>>
    
    // Explicit version (verbose!)
    let grades2: HashMap<&str, Vec<i32>> = 
        vec![
            ("Alice", vec![90, 85, 92]),
            ("Bob", vec![78, 82, 88]),
        ]
        .into_iter()
        .collect();
}
```

### Example 8: With Result and Option

```rust
use std::collections::HashMap;

fn get_score(scores: &HashMap<String, i32>, name: &str) -> Option<i32> {
    // The return type tells compiler this is Option<i32>
    let result: Option<_> = scores.get(name).copied();
    //          ^^^^^^^^
    //          Infers Option<i32>
    result
}
```

---

## Pattern Matching with `_`

`_` also means "I don't care about this value" in patterns:

```rust
// Ignore specific values
match value {
    0 => println!("zero"),
    _ => println!("something else"),
//  ^
//  Catch-all pattern
}

// Ignore tuple elements
let (x, _, z) = (1, 2, 3);  // Ignore middle value
//      ^

// Ignore in closures
vec.iter().enumerate().for_each(|(_, value)| {
    //                              ^
    //                              Ignore index
    println!("{}", value);
});
```

---

## Best Practices

### ✅ **Do Use `_` When:**

1. **Type is obvious from context:**
   ```rust
   let sum: i32 = numbers.iter().sum();
   let doubled: Vec<_> = numbers.iter().map(|x| x * 2).collect();
   //           ^^^^^^ Clear from the closure
   ```

2. **Avoiding repetition:**
   ```rust
   // ✅ Clean
   let map: HashMap<_, _> = data.into_iter().collect();
   
   // ❌ Verbose
   let map: HashMap<String, Vec<i32>> = data.into_iter().collect();
   ```

3. **Ignoring unused values:**
   ```rust
   let (x, _, z) = tuple;  // Don't need middle value
   ```

### ❌ **Don't Use `_` When:**

1. **Public API function signatures:**
   ```rust
   // ❌ Bad - unclear for users
   pub fn process(data: Vec<_>) -> Vec<_> { ... }
   
   // ✅ Good - explicit
   pub fn process<T>(data: Vec<T>) -> Vec<T> { ... }
   ```

2. **Type is not obvious:**
   ```rust
   // ❌ Unclear
   let result: Vec<_> = complex_operation();
   
   // ✅ Clear
   let result: Vec<(String, i32)> = complex_operation();
   ```

---

## Your Original Code Explained Step-by-Step

```rust
fn sort_map_multi_field(map: &HashMap<String, i32>) -> Vec<(&String, &i32)> {
    //                                                     ^^^^^^^^^^^^^^^^^^^
    //                                                     Return type provides context
    
    let mut entries: Vec<_> = map.iter().collect();
    //               ^^^^^^   ^^^^^^^^^ Iterator<Item = (&String, &i32)>
    //               Inferred: Vec<(&String, &i32)>
    
    entries.sort_by(|a, b| {
        //           ^ ^
        //           Both are (&String, &i32) tuples
        //           because Vec<_> was inferred above
        
        match b.1.cmp(a.1) {
            //  ^^^ .1 accesses the i32 (second element)
            std::cmp::Ordering::Equal => {
                a.0.cmp(b.0)
                // .0 accesses the String (first element)
            }
            other => other,
        }
    });
    
    entries
}
```

### Inference Chain:
1. `map: &HashMap<String, i32>` → map's type is known
2. `map.iter()` → produces `Iterator<Item = (&String, &i32)>`
3. `.collect()` → needs to become some collection
4. `Vec<_>` → "Make it a Vec of... whatever the iterator produces"
5. Return type `Vec<(&String, &i32)>` → confirms the inference
6. **Result:** `Vec<_>` becomes `Vec<(&String, &i32)>`

---

## Comparison: Explicit vs Inferred

```rust
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert("Alice".to_string(), 95);
    map.insert("Bob".to_string(), 87);
    
    // Fully explicit (verbose but clear)
    let entries1: Vec<(&String, &i32)> = map.iter().collect();
    
    // Partial inference (idiomatic Rust)
    let entries2: Vec<_> = map.iter().collect();
    
    // Full inference (if return type or later use provides context)
    let entries3 = map.iter().collect::<Vec<_>>();
    
    // All three are identical!
    assert_eq!(entries1, entries2);
    assert_eq!(entries2, entries3);
}
```

---

## Summary

| Syntax | Meaning | Example |
|--------|---------|---------|
| `Vec<_>` | "Vec of something, you figure it out" | `let v: Vec<_> = (0..10).collect();` |
| `HashMap<_, _>` | "HashMap with inferred key and value" | `let m: HashMap<_, _> = data.into_iter().collect();` |
| `Option<_>` | "Option of something inferred" | `let opt: Option<_> = Some(42);` |
| `::<_>` | Turbofish with inference | `data.collect::<Vec<_>>()` |
| `let (x, _, z)` | Ignore pattern element | Ignore middle tuple value |

### Key Takeaways:
1. ✅ `_` = "compiler, you figure this out"
2. ✅ Works in variable declarations and type annotations
3. ❌ Doesn't work in function signatures
4. ✅ Makes code cleaner when type is obvious
5. ✅ Also used in patterns to ignore values

---

**The golden rule:** Use `_` when the type is clear from context. When in doubt, be explicit for readability! 🦀
