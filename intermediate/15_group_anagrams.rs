// LeetCode 49 — Group Anagrams  (Java: GroupAnagrams.java, GroupAnagramsProgram.java,
//                                GroupingWordsThatHaveTheSameCharactersAnagrams.java)
// Given an array of strings, group the anagrams together.
//
// Three approaches implemented:
//   1. Sorted-string signature       — O(n · k log k)
//   2. Character-count signature     — O(n · k)   (26-slot array key, fastest)
//   3. Prime-product signature       — O(n · k)   (math trick, no hashing of arrays)
//
// Rust teaching points: HashMap entry API, or_insert with Vec, array as a hashable
// key (works out of the box since arrays implement Hash + Eq), FromIterator.

use std::collections::HashMap;

// ── Approach 1: sort each word's chars as the group key ──────────────────────
fn group_anagrams_sorted(words: &[&str]) -> Vec<Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for &w in words {
        // signature: sorted characters, e.g. "eat" -> "aet"
        let mut sig: Vec<char> = w.chars().collect();
        sig.sort_unstable();
        map.entry(sig.into_iter().collect())
           .or_default()
           .push(w.to_string());
    }
    // deterministic output: sort groups by their first member
    let mut groups: Vec<Vec<String>> = map.into_values().collect();
    groups.sort_by(|a, b| a[0].cmp(&b[0]));
    groups
}

// ── Approach 2: 26-slot character-count array as the key ─────────────────────
// Arrays [u8; 26] implement Hash + Eq, so they can be HashMap keys directly —
// this is the trick most Java devs miss (Java needs the equivalent int[26]
// encoded as a String key, or streams to do this).
fn char_signature(s: &str) -> [u8; 26] {
    let mut sig = [0u8; 26];
    for c in s.bytes() {
        if c.is_ascii_lowercase() {
            sig[(c - b'a') as usize] += 1;
        }
    }
    sig
}

fn group_anagrams_count(words: &[&str]) -> Vec<Vec<String>> {
    let mut map: HashMap<[u8; 26], Vec<String>> = HashMap::new();
    for &w in words {
        map.entry(char_signature(w)).or_default().push(w.to_string());
    }
    let mut groups: Vec<Vec<String>> = map.into_values().collect();
    groups.sort_by(|a, b| a[0].cmp(&b[0]));
    groups
}

// ── Approach 3: product of primes (a=2, b=3, c=5, ...) as the key ────────────
// Anagrams share the same prime product because multiplication is commutative.
// Caveat: with very long words the product overflows — shown here as the classic
// interview talking point, with u128 to mitigate.
fn prime_signature(s: &str) -> u128 {
    const PRIMES: [u128; 26] = [
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67,
        71, 73, 79, 83, 89, 97, 101,
    ];
    let mut product: u128 = 1;
    for c in s.bytes() {
        if c.is_ascii_lowercase() {
            product = product.saturating_mul(PRIMES[(c - b'a') as usize]);
        }
    }
    product
}

fn group_anagrams_prime(words: &[&str]) -> Vec<Vec<String>> {
    let mut map: HashMap<u128, Vec<String>> = HashMap::new();
    for &w in words {
        map.entry(prime_signature(w)).or_default().push(w.to_string());
    }
    let mut groups: Vec<Vec<String>> = map.into_values().collect();
    groups.sort_by(|a, b| a[0].cmp(&b[0]));
    groups
}

// ── Bonus: two words anagram check (the LC 242 core behind grouping) ─────────
fn is_anagram(a: &str, b: &str) -> bool {
    char_signature(a) == char_signature(b)
}

fn main() {
    // LeetCode example 1
    let words = ["eat", "tea", "tan", "ate", "nat", "bat"];

    println!("Input: {:?}\n", words);

    println!("Approach 1 — sorted-signature (O(n·k log k)):");
    for g in group_anagrams_sorted(&words) { println!("   {:?}", g); }

    println!("\nApproach 2 — char-count signature (O(n·k), array as HashMap key):");
    for g in group_anagrams_count(&words) { println!("   {:?}", g); }

    println!("\nApproach 3 — prime-product signature (O(n·k), math trick):");
    for g in group_anagrams_prime(&words) { println!("   {:?}", g); }

    // LeetCode example 2 — edge cases
    let edge = [""];
    println!("\nEdge case — empty string: {:?}", group_anagrams_count(&edge));

    let single = ["a"];
    println!("Edge case — single char:  {:?}", group_anagrams_count(&single));

    // LeetCode example 3
    let big = ["cab","tin","pew","duh","may","ill","buy","bar","max","doc"];
    println!("\nLarger input (LC example 3):");
    for g in group_anagrams_count(&big) { println!("   {:?}", g); }

    // Anagram check
    println!("\nPairwise anagram checks:");
    for (a, b) in [("eat","tea"), ("listen","silent"), ("rat","tar"), ("hello","world")] {
        println!("   {} vs {} -> {}", a, b, is_anagram(a, b));
    }
}
