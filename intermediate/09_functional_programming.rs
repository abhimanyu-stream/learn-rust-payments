// Java: FunctionAndConsumerAndPredicate.java, BiFunctionAndBiConsumerAndBiPredicate.java,
//       CustomFunctionalInterface.java, UnderstandFunctionalInterfaceAndLamdaFunctionUsage.java,
//       FunctionalInterfaceWithDefaultMethod.java, AveragePatternSumMapCountMapAvgMap.java,
//       Java8AdvancedStreams.java, StreamAndMapAndReduce.java, ParallelStreamAndReduce.java
// Rust: closures, Fn/FnMut/FnOnce, combinators, rayon-free parallel simulation.

// ---------- 1. Function / Consumer / Predicate equivalents ----------
//            Rust uses closures + generic Fn bounds instead of @FunctionalInterface

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
fn apply_if<P: Fn(i32) -> bool>(pred: P, x: i32) -> Option<i32> {
    if pred(x) { Some(x) } else { None }
}
fn consume<F: Fn(&str)>(f: F, s: &str) { f(s); }

// BiFunction
fn bi_apply<F: Fn(i32, i32) -> i32>(f: F, a: i32, b: i32) -> i32 { f(a, b) }

// ---------- 2. Function composition (andThen / compose) ----------
fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    move |x| g(f(x))
}

// ---------- 3. Custom functional interface (trait alias pattern) ----------
trait Transformer {
    fn transform(&self, s: &str) -> String;
    // default method
    fn then_print(&self, s: &str) { println!("    -> {}", self.transform(s)); }
}

struct UpperCase;
struct Trimmer;

impl Transformer for UpperCase {
    fn transform(&self, s: &str) -> String { s.to_uppercase() }
}
impl Transformer for Trimmer {
    fn transform(&self, s: &str) -> String { s.trim().to_string() }
}

// ---------- 4. Iterator pipelines mirroring Java Stream API ----------
#[derive(Debug, Clone)]
struct Product { name: String, category: String, price: f64 }

fn stream_queries() {
    let products = vec![
        Product { name: "Laptop".into(),  category: "Electronics".into(), price: 999.99 },
        Product { name: "Phone".into(),   category: "Electronics".into(), price: 699.99 },
        Product { name: "Desk".into(),    category: "Furniture".into(),   price: 299.99 },
        Product { name: "Chair".into(),   category: "Furniture".into(),   price: 199.99 },
        Product { name: "Monitor".into(), category: "Electronics".into(), price: 399.99 },
    ];

    // filter + map + collect (Java Stream)
    let expensive: Vec<&str> = products.iter()
        .filter(|p| p.price > 400.0)
        .map(|p| p.name.as_str())
        .collect();
    println!("  Expensive (>400): {:?}", expensive);

    // groupBy category (Java Collectors.groupingBy)
    let mut by_cat: std::collections::HashMap<&str, Vec<&Product>> = std::collections::HashMap::new();
    for p in &products { by_cat.entry(&p.category).or_default().push(p); }
    for (cat, prods) in &by_cat {
        let names: Vec<&str> = prods.iter().map(|p| p.name.as_str()).collect();
        println!("  {}: {:?}", cat, names);
    }

    // average price per category
    for (cat, prods) in &by_cat {
        let avg = prods.iter().map(|p| p.price).sum::<f64>() / prods.len() as f64;
        println!("  {} avg price: {:.2}", cat, avg);
    }

    // reduce: total sum
    let total: f64 = products.iter().map(|p| p.price).sum();
    println!("  Total sum: {:.2}", total);

    // flatMap equivalent: list of name-words
    let all_words: Vec<&str> = products.iter()
        .flat_map(|p| p.name.split_whitespace())
        .collect();
    println!("  All words (flatMap): {:?}", all_words);
}

// ---------- 5. FnOnce / FnMut / Fn distinction ----------
fn once_consumer<F: FnOnce(String)>(f: F, s: String) { f(s); }
fn mut_counter<F: FnMut(i32) -> i32>(mut f: F, runs: i32) {
    for i in 0..runs { println!("    FnMut pass {}: {}", i, f(i)); }
}

fn main() {
    println!("1. Function / Consumer / Predicate:");
    println!("  double(5)       = {}", apply(|x| x * 2, 5));
    println!("  square(4)       = {}", apply(|x| x * x, 4));
    println!("  apply_if >3 (5) = {:?}", apply_if(|x| x > 3, 5));
    println!("  apply_if >3 (2) = {:?}", apply_if(|x| x > 3, 2));
    consume(|s| println!("  consumer: {}", s), "hello rust");
    println!("  BiFunction(3+7) = {}", bi_apply(|a, b| a + b, 3, 7));

    println!("\n2. Function composition (andThen):");
    let double_then_add10 = compose(|x| x * 2, |x| x + 10);
    println!("  compose(double, +10)(5) = {}", double_then_add10(5));

    println!("\n3. Custom Transformer trait:");
    let uc = UpperCase;
    let tr = Trimmer;
    uc.then_print("hello rust");
    tr.then_print("  trimmed  ");

    println!("\n4. Stream API-style iterator queries:");
    stream_queries();

    println!("\n5. FnOnce / FnMut:");
    once_consumer(|s| println!("  FnOnce consumed: {}", s), "one-time-use".into());
    let mut accumulated = 0;
    mut_counter(|x| { accumulated += x; accumulated }, 5);
}
