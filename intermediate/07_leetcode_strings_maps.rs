// LeetCode programs from Java catalog — string + map focused:
// LC 3  : Longest Substring Without Repeating Characters  — sliding window
// LC 5  : Longest Palindromic Substring                   — expand around center
// LC 49 : Group Anagrams                                  — sort-key HashMap
// LC 242: Valid Anagram                                   — freq map
// LC 383: Ransom Note                                     — freq map
// LC 20 : Valid Parentheses                               — stack
// LC 125: Valid Palindrome                                — two pointers
// LC 1047: Remove All Adjacent Duplicates                 — stack
// LC 387: First Unique Character                          — freq array
// LC 412: FizzBuzz                                        — classic

use std::collections::HashMap;

// LC 3 — Longest Substring Without Repeating Characters
fn length_of_longest_substring(s: &str) -> usize {
    let chars: Vec<char> = s.chars().collect();
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let (mut lo, mut best) = (0, 0);
    for (hi, &c) in chars.iter().enumerate() {
        if let Some(&prev) = last_seen.get(&c) {
            lo = lo.max(prev + 1);
        }
        last_seen.insert(c, hi);
        best = best.max(hi - lo + 1);
    }
    best
}

// LC 5 — Longest Palindromic Substring (expand around center)
fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n == 0 { return String::new(); }
    let (mut start, mut max_len) = (0, 1);
    let expand = |mut lo: i64, mut hi: i64| -> usize {
        while lo >= 0 && hi < n as i64 && chars[lo as usize] == chars[hi as usize] {
            lo -= 1; hi += 1;
        }
        (hi - lo - 1) as usize
    };
    for i in 0..n {
        let odd  = expand(i as i64, i as i64);
        let even = if i + 1 < n { expand(i as i64, (i + 1) as i64) } else { 1 };
        let len = odd.max(even);
        if len > max_len {
            max_len = len;
            start = i - (len - 1) / 2;
        }
    }
    chars[start..start + max_len].iter().collect()
}

// LC 49 — Group Anagrams
fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for w in words {
        let mut key: Vec<char> = w.chars().collect();
        key.sort_unstable();
        map.entry(key.into_iter().collect()).or_default().push(w);
    }
    map.into_values().collect()
}

// LC 383 — Ransom Note
fn can_construct(ransomNote: &str, magazine: &str) -> bool {
    let mut freq = [0i32; 26];
    for c in magazine.chars().filter(|c| c.is_ascii_lowercase()) {
        freq[c as usize - b'a' as usize] += 1;
    }
    for c in ransomNote.chars().filter(|c| c.is_ascii_lowercase()) {
        let i = c as usize - b'a' as usize;
        freq[i] -= 1;
        if freq[i] < 0 { return false; }
    }
    true
}

// LC 125 — Valid Palindrome (alphanumeric only)
fn is_palindrome_lc125(s: &str) -> bool {
    let clean: String = s.chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    clean == clean.chars().rev().collect::<String>()
}

// LC 1047 — Remove All Adjacent Duplicates
fn remove_adjacent_duplicates(s: &str) -> String {
    let mut stack: Vec<char> = Vec::new();
    for c in s.chars() {
        if stack.last() == Some(&c) { stack.pop(); } else { stack.push(c); }
    }
    stack.into_iter().collect()
}

// LC 387 — First Unique Character
fn first_uniq_char(s: &str) -> i32 {
    let mut freq = [0u32; 26];
    for c in s.chars() { freq[c as usize - b'a' as usize] += 1; }
    for (i, c) in s.chars().enumerate() {
        if freq[c as usize - b'a' as usize] == 1 { return i as i32; }
    }
    -1
}

// LC 412 — FizzBuzz
fn fizz_buzz(n: u32) -> Vec<String> {
    (1..=n).map(|i| match (i % 3, i % 5) {
        (0, 0) => "FizzBuzz".into(),
        (0, _) => "Fizz".into(),
        (_, 0) => "Buzz".into(),
        _      => i.to_string(),
    }).collect()
}

fn main() {
    println!("LC 3  longest substr no repeat \"abcabcbb\" = {}", length_of_longest_substring("abcabcbb"));
    println!("LC 3  longest substr no repeat \"pwwkew\"   = {}", length_of_longest_substring("pwwkew"));

    println!("LC 5  longest palindrome \"babad\" = {:?}", longest_palindrome("babad"));
    println!("LC 5  longest palindrome \"cbbd\"  = {:?}", longest_palindrome("cbbd"));

    let words = vec!["eat","tea","tan","ate","nat","bat"].iter().map(|s| s.to_string()).collect();
    println!("LC 49 group anagrams: {:?}", group_anagrams(words));

    println!("LC 383 can construct \"aa\" from \"aab\" = {}", can_construct("aa", "aab"));
    println!("LC 383 can construct \"aa\" from \"ab\"  = {}", can_construct("aa", "ab"));

    println!("LC 125 valid palindrome \"A man, a plan...\" = {}", is_palindrome_lc125("A man, a plan, a canal: Panama"));
    println!("LC 125 valid palindrome \"race a car\"       = {}", is_palindrome_lc125("race a car"));

    println!("LC 1047 remove adjacent duplicates \"abbaca\" = {:?}", remove_adjacent_duplicates("abbaca"));
    println!("LC 1047 remove adjacent duplicates \"azxxzy\" = {:?}", remove_adjacent_duplicates("azxxzy"));

    println!("LC 387 first unique char \"leetcode\" = {}", first_uniq_char("leetcode"));
    println!("LC 387 first unique char \"aabb\"     = {}", first_uniq_char("aabb"));

    println!("LC 412 FizzBuzz(1..=15): {:?}", fizz_buzz(15));
}
