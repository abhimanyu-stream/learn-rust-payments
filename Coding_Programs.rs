use std::collections::HashMap;

fn is_anagram(s: &str, t: &str) -> bool {
    if s.len() != t.len() {
        return false;
    }

    let mut map = HashMap::new();

    for c in s.chars() {
        *map.entry(c).or_insert(0) += 1;
    }

    for c in t.chars() {
        match map.get_mut(&c) {
            Some(count) => {
                *count -= 1;
                if *count == 0 {
                    map.remove(&c);
                }
            }
            None => return false,
        }
    }

    map.is_empty()
}

fn main() {
    println!("Hello, world!");
     let result = is_anagram("racecar", "carrace");
    println!("Are anagrams? {}", result);
    
}

