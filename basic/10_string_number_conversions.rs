// Java: ConvertStringIntoMap.java, CharacterToASCIIOrNumericValue.java, DigitSum.java,
//       Java17Feature.java (text blocks / multiline strings), CardTypeDetector.java,
//       ValidateCreditCardNumberAndMapProperty.java
// Rust: type conversions, parsing, ASCII ops, credit card Luhn check.

use std::collections::HashMap;

// ---------- String <-> number conversions ----------
fn conversions() {
    let n: i32 = "42".parse().unwrap();
    let s = n.to_string();
    println!("  \"42\" -> i32: {}", n);
    println!("  {} -> String: {:?}", n, s);

    let f: f64 = "3.14".parse().unwrap();
    println!("  \"3.14\" -> f64: {}", f);

    // safe parse with error handling
    let bad: Result<i32, _> = "abc".parse();
    println!("  \"abc\".parse::<i32>() -> {:?}", bad);
}

// ---------- ASCII / char operations ----------
fn ascii_ops() {
    let c = 'A';
    println!("  '{}' as u8 = {}", c, c as u8);
    println!("  'a' as u8 = {}", 'a' as u8);
    println!("  65u8 as char = '{}'", 65u8 as char);

    // is_alphabetic, is_digit, to_uppercase, to_lowercase
    let chars = ['a', 'Z', '5', '!'];
    for &ch in &chars {
        println!("  '{}': alpha={} digit={} upper={}", ch,
                 ch.is_alphabetic(), ch.is_ascii_digit(), ch.is_uppercase());
    }

    // Print ASCII table A-Z
    print!("  A-Z: ");
    for c in b'A'..=b'Z' { print!("{}({}) ", c as char, c); }
    println!();
}

// ---------- Card type detector ----------
fn detect_card_type(number: &str) -> &'static str {
    let n = number.replace(' ', "");
    if n.starts_with("4") && (n.len() == 13 || n.len() == 16) { return "Visa"; }
    if (n.starts_with("51") || n.starts_with("52") || n.starts_with("53") ||
        n.starts_with("54") || n.starts_with("55")) && n.len() == 16 { return "MasterCard"; }
    if (n.starts_with("34") || n.starts_with("37")) && n.len() == 15 { return "Amex"; }
    if n.starts_with("6011") && n.len() == 16 { return "Discover"; }
    "Unknown"
}

// ---------- Luhn algorithm — credit card checksum ----------
fn luhn_check(number: &str) -> bool {
    let digits: Vec<u32> = number.chars()
        .filter(|c| c.is_ascii_digit())
        .filter_map(|c| c.to_digit(10))
        .collect();
    if digits.len() < 2 { return false; }
    let sum: u32 = digits.iter().rev().enumerate().map(|(i, &d)| {
        if i % 2 == 1 {
            let doubled = d * 2;
            if doubled > 9 { doubled - 9 } else { doubled }
        } else { d }
    }).sum();
    sum % 10 == 0
}

// ---------- Multiline string (Java: text blocks """) ----------
fn multiline_strings() {
    let json = r#"
    {
        "name": "Rust",
        "type": "systems",
        "year": 2010
    }
    "#;
    println!("  Multiline (raw) string:\n{}", json);

    // string formatting (Java: String.format)
    let name = "World";
    let count = 42;
    let msg = format!("Hello, {}! You have {} messages.", name, count);
    println!("  format!: {}", msg);
}

// ---------- Split and collect into map ----------
fn string_to_map(input: &str) -> HashMap<String, String> {
    input.split(',')
        .filter_map(|pair| {
            let mut it = pair.splitn(2, '=');
            Some((it.next()?.trim().to_string(), it.next()?.trim().to_string()))
        })
        .collect()
}

fn main() {
    println!("1. Type conversions:");
    conversions();

    println!("\n2. ASCII / char ops:");
    ascii_ops();

    println!("\n3. Card type detector:");
    for card in ["4111111111111111", "5500005555555559", "371449635398431", "6011111111111117"] {
        println!("  {} -> {} (Luhn: {})", card, detect_card_type(card), luhn_check(card));
    }

    println!("\n4. Multiline strings:");
    multiline_strings();

    println!("\n5. String to map:");
    let m = string_to_map("name=Rust, year=2015, kind=systems");
    for (k, v) in &m { println!("  {} = {}", k, v); }
}
