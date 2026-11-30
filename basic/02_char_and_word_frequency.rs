// Java: CountCharacterFrequencyHashMap.java, CountWordFrequencyHashMap.java,
//       FirstNonRepeatedCharacterInString.java, FindDuplicateCharsFromStringUsingStreamAPI.java,
//       FindFirstRepeatedCharFromStringUsingStreamAPI.java, CharacterCountPrintItTheNumberOfTimeItIsPresent.java
// Rust: HashMap frequency counting, first non-repeating / repeating char.

use std::collections::HashMap;

fn char_frequency(s: &str) -> HashMap<char, usize> {
    let mut map = HashMap::new();
    for c in s.chars() {
        *map.entry(c).or_insert(0) += 1;
    }
    map
}

fn word_frequency(s: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in s.split_whitespace() {
        *map.entry(w.to_string()).or_insert(0) += 1;
    }
    map
}

fn first_non_repeating_char(s: &str) -> Option<char> {
    let freq = char_frequency(s);
    s.chars().find(|&c| freq.get(&c) == Some(&1))
}

fn first_repeating_char(s: &str) -> Option<char> {
    let freq = char_frequency(s);
    s.chars().find(|&c| freq.get(&c).copied().unwrap_or(0) > 1)
}

fn duplicate_chars(s: &str) -> Vec<char> {
    let freq = char_frequency(s);
    let mut dups: Vec<char> = freq.iter().filter(|(_, &n)| n > 1).map(|(c, _)| *c).collect();
    dups.sort();
    dups
}

// Print characters in order of frequency (desc), ties broken alphabetically
fn print_by_frequency(s: &str) {
    let freq = char_frequency(s);
    let mut v: Vec<(char, usize)> = freq.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (c, n) in v {
        println!("  '{}' -> {}", c, n);
    }
}

fn main() {
    let text = "programming";
    println!("Char frequency of \"{}\":", text);
    let mut freq: Vec<_> = char_frequency(text).into_iter().collect();
    freq.sort_by_key(|(c, _)| *c);
    for (c, n) in freq {
        println!("  '{}' -> {}", c, n);
    }

    println!("\nWord frequency:");
    for (w, n) in word_frequency("the quick the lazy the dog") {
        println!("  {} -> {}", w, n);
    }

    println!("\nFirst non-repeating char in \"swiss\": {:?}", first_non_repeating_char("swiss"));
    println!("First repeating char in \"swiss\":    {:?}", first_repeating_char("swiss"));
    println!("Duplicate chars in \"programming\":   {:?}", duplicate_chars("programming"));

    println!("\nChars by frequency of \"mississippi\":");
    print_by_frequency("mississippi");
}
