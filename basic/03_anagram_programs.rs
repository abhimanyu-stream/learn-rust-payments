// Java: AnagramCheck.java, CheckWhetherTwoWordsAreAnagrams.java, GroupAnagrams.java (LeetCode 49)
// Rust: anagram check via sorted chars + group anagrams using a HashMap keyed by sorted signature.

use std::collections::HashMap;

fn is_anagram(s: &str, t: &str) -> bool {
    let mut a: Vec<char> = s.chars().collect();
    let mut b: Vec<char> = t.chars().collect();
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for w in words {
        let mut sig: Vec<char> = w.chars().collect();
        sig.sort_unstable();
        groups.entry(sig.into_iter().collect()).or_default().push(w.to_string());
    }
    groups.into_values().collect()
}

fn main() {
    println!("\"racecar\" vs \"carrace\" -> {}", is_anagram("racecar", "carrace"));
    println!("\"listen\"  vs \"silent\"  -> {}", is_anagram("listen", "silent"));
    println!("\"hello\"   vs \"world\"   -> {}", is_anagram("hello", "world"));

    let words = ["eat", "tea", "tan", "ate", "nat", "bat"];
    println!("\nGroup anagrams of {:?}:", words);
    for group in group_anagrams(&words) {
        println!("  {:?}", group);
    }
}
