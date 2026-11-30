// Java: FileHandling.java, FileSearch.java, WordCountProgram.java,
//       LearnAllAboutSerialization*.java (5 files), StringManipulation.java,
//       JavaStringConstantPool.java, RealJavaRegexProgram.java
// Rust: std::fs, BufReader/BufWriter, serde-free JSON (manual), regex-style string ops,
//       word count, file search — all std only.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

// ── 1. File writing (FileOutputStream / BufferedWriter) ───────────────────────
fn write_file(path: &str, content: &str) -> io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(content.as_bytes())?;
    println!("   Written to {}", path);
    Ok(())
}

// ── 2. File reading line-by-line (BufferedReader) ──────────────────────────────
fn read_lines(path: &str) -> io::Result<Vec<String>> {
    let f = File::open(path)?;
    BufReader::new(f).lines().collect()
}

// ── 3. Append to file ──────────────────────────────────────────────────────────
fn append_file(path: &str, content: &str) -> io::Result<()> {
    let mut f = OpenOptions::new().append(true).open(path)?;
    writeln!(f, "{}", content)?;
    Ok(())
}

// ── 4. Word count (WordCountProgram.java) ─────────────────────────────────────
fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in text.split_whitespace() {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if !w.is_empty() { *map.entry(w).or_insert(0) += 1; }
    }
    map
}

// ── 5. File search (FileSearch.java — walk dir, filter by extension) ──────────
fn find_files(dir: &str, ext: &str) -> Vec<String> {
    let mut results = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                if let Some(x) = p.extension() {
                    if x == ext { results.push(p.display().to_string()); }
                }
            }
        }
    }
    results
}

// ── 6. Serialization / Deserialization (manual JSON — serde-free) ─────────────
//    Java: writeObject / readObject, ObjectInputStream, ObjectOutputStream
#[derive(Debug, Clone)]
struct Person { name: String, age: u32, email: String }

impl Person {
    fn to_json(&self) -> String {
        format!(r#"{{"name":"{}","age":{},"email":"{}"}}"#, self.name, self.age, self.email)
    }

    fn from_json(s: &str) -> Option<Self> {
        // minimal hand-rolled parser for this fixed schema
        let get = |key: &str, s: &str| -> Option<String> {
            let pat = format!("\"{}\":", key);
            let start = s.find(&pat)? + pat.len();
            let s = s[start..].trim_start();
            if s.starts_with('"') {
                let s = &s[1..];
                let end = s.find('"')?;
                Some(s[..end].to_string())
            } else {
                let end = s.find(|c: char| !c.is_ascii_digit())?;
                Some(s[..end].to_string())
            }
        };
        Some(Person {
            name:  get("name", s)?,
            age:   get("age", s)?.parse().ok()?,
            email: get("email", s)?,
        })
    }
}

// ── 7. String constant pool / interning (JavaStringConstantPool) ──────────────
//    Rust has no string pool, but &'static str is interned at compile time.
fn string_pool_demo() {
    // string literals are always &'static str — same pointer if identical
    let s1: &'static str = "hello";
    let s2: &'static str = "hello";
    println!("   s1 == s2 (value): {}", s1 == s2);
    println!("   same ptr: {}", std::ptr::eq(s1 as *const str, s2 as *const str));

    // String (heap) vs &str (reference)
    let heap1 = String::from("world");
    let heap2 = String::from("world");
    println!("   heap1 == heap2 (value): {}", heap1 == heap2);
    println!("   heap1 == heap2 (ptr):   {}", std::ptr::eq(heap1.as_str(), heap2.as_str()));
}

// ── 8. Regex-style string operations (RealJavaRegexProgram) ──────────────────
//    std::only: split, contains, starts_with, ends_with, replace, matches via chars
fn regex_style_ops() {
    let email = "user@example.com";
    println!("   is email: {}", email.contains('@') && email.contains('.'));

    let phone = "9876543210";
    let is_phone = phone.len() == 10 && phone.chars().all(|c| c.is_ascii_digit());
    println!("   is 10-digit phone: {}", is_phone);

    // remove all non-alphanumeric
    let messy = "hello! @world#123";
    let clean: String = messy.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect();
    println!("   cleaned '{}' -> '{}'", messy, clean);

    // extract numbers from string
    let mixed = "order123shipped456items";
    let nums: String = mixed.chars().filter(|c| c.is_ascii_digit()).collect();
    println!("   digits in '{}' -> '{}'", mixed, nums);

    // replace multiple spaces with one
    let padded = "hello    world   rust";
    let single: String = padded.split_whitespace().collect::<Vec<_>>().join(" ");
    println!("   normalised: '{}'", single);
}

fn main() {
    // File I/O
    let tmp = std::env::temp_dir().join("rust_demo.txt");
    let path = tmp.to_str().unwrap();

    println!("1. File write/read/append:");
    write_file(path, "line 1\nline 2\nline 3\n").unwrap();
    append_file(path, "line 4").unwrap();
    let lines = read_lines(path).unwrap();
    println!("   read {} lines: {:?}", lines.len(), lines);
    let _ = fs::remove_file(path);

    println!("\n2. Word count:");
    let text = "the quick brown fox jumps over the lazy dog the fox";
    let mut wc: Vec<_> = word_count(text).into_iter().collect();
    wc.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (w, c) in wc.iter().take(5) { println!("   {:10} -> {}", w, c); }

    println!("\n3. File search (.rs in basic/):");
    let found = find_files("E:\\devops-ml\\learn-rust\\basic", "rs");
    println!("   found {} .rs files", found.len());
    for f in found.iter().take(3) { println!("   {}", f); }

    println!("\n4. Serialization (manual JSON):");
    let p = Person { name: "Alice".into(), age: 30, email: "alice@rust.io".into() };
    let json = p.to_json();
    println!("   serialized:   {}", json);
    let back = Person::from_json(&json);
    println!("   deserialized: {:?}", back);

    println!("\n5. String constant pool:");
    string_pool_demo();

    println!("\n6. Regex-style string ops:");
    regex_style_ops();
}
