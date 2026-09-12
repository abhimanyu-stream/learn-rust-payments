# Rust Coding Exercises for Interview Preparation

> Comprehensive collection of Rust coding problems adapted from Java interview questions. This guide covers data structures, algorithms, string manipulation, and common interview patterns using Rust's idiomatic approaches.

---

## Table of Contents

1. [Array & Vector Operations](#1-array--vector-operations)
2. [String Manipulation](#2-string-manipulation)
3. [HashMap & Frequency Counting](#3-hashmap--frequency-counting)
4. [Sorting Algorithms](#4-sorting-algorithms)
5. [Two Pointers & Sliding Window](#5-two-pointers--sliding-window)
6. [Stack & Queue Problems](#6-stack--queue-problems)
7. [Iterator & Functional Programming](#7-iterator--functional-programming)
8. [Advanced Problems](#8-advanced-problems)

---

## 1. Array & Vector Operations

### 1.1 Find Second Largest Number in Array

**Problem:** Given an array of integers, find the second largest number.

**Java Reference:** `FindSecondLargestNumberInArray.java`

```rust
fn find_second_largest(arr: &[i32]) -> Option<i32> {
    let mut largest = i32::MIN;
    let mut second_largest = i32::MIN;
    
    for &num in arr {
        if num > largest {
            second_largest = largest;
            largest = num;
        } else if num < largest && num > second_largest {
            second_largest = num;
        }
    }
    
    if second_largest == i32::MIN {
        None
    } else {
        Some(second_largest)
    }
}

// Using iterators (Rust idiomatic way)
fn find_second_largest_iter(arr: &[i32]) -> Option<i32> {
    let mut sorted: Vec<i32> = arr.iter().copied().collect();
    sorted.sort_by(|a, b| b.cmp(a)); // Descending order
    sorted.into_iter().nth(1)
}

fn main() {
    let arr = vec![5, 2, 10, 9, 8, 3];
    
    // Method 1: O(n) time, O(1) space
    match find_second_largest(&arr) {
        Some(num) => println!("Second largest (O(n)): {}", num),
        None => println!("No second largest found"),
    }
    
    // Method 2: Using iterator (more functional)
    match find_second_largest_iter(&arr) {
        Some(num) => println!("Second largest (Iterator): {}", num),
        None => println!("No second largest found"),
    }
}
```

**Key Concepts:**
- `Option<T>` for handling missing values
- Iterator methods: `iter()`, `copied()`, `nth()`
- Custom comparators with `sort_by()`

---

### 1.2 Find Missing Number in Array

**Problem:** Given an array containing n-1 numbers from 1 to n, find the missing number.

```rust
fn find_missing_number(arr: &[i32], n: i32) -> i32 {
    // Using sum formula: sum = n * (n + 1) / 2
    let expected_sum = n * (n + 1) / 2;
    let actual_sum: i32 = arr.iter().sum();
    expected_sum - actual_sum
}

// Using XOR approach (alternative)
fn find_missing_number_xor(arr: &[i32], n: i32) -> i32 {
    let mut xor_all = 0;
    let mut xor_arr = 0;
    
    // XOR all numbers from 1 to n
    for i in 1..=n {
        xor_all ^= i;
    }
    
    // XOR all array elements
    for &num in arr {
        xor_arr ^= num;
    }
    
    xor_all ^ xor_arr
}

fn main() {
    let arr = vec![1, 2, 4, 5, 6];
    let n = 6;
    
    println!("Missing number: {}", find_missing_number(&arr, n));
    println!("Missing number (XOR): {}", find_missing_number_xor(&arr, n));
}
```

**Key Concepts:**
- Mathematical approach using sum formula
- XOR properties for bit manipulation
- `iter().sum()` for aggregation

---

### 1.3 Two Sum Problem - Find Indices

**Problem:** Given an array and a target sum, find indices of two numbers that add up to the target.

**Java Reference:** `TwoSumFindIndexesIntArray.java`

```rust
use std::collections::HashMap;

// Approach 1: Brute Force - O(n²)
fn two_sum_brute_force(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    for i in 0..nums.len() {
        for j in (i + 1)..nums.len() {
            if nums[i] + nums[j] == target {
                return Some((i, j));
            }
        }
    }
    None
}

// Approach 2: HashMap - O(n) time, O(n) space
fn two_sum_hashmap(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut map: HashMap<i32, usize> = HashMap::new();
    
    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        
        if let Some(&j) = map.get(&complement) {
            return Some((j, i));
        }
        
        map.insert(num, i);
    }
    
    None
}

// Find all pairs (not just indices)
fn two_sum_all_pairs(nums: &[i32], target: i32) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    
    for i in 0..nums.len() {
        for j in (i + 1)..nums.len() {
            if nums[i] + nums[j] == target {
                result.push((i, j));
            }
        }
    }
    
    result
}

fn main() {
    let nums = vec![9, 9, 7, 8, 3, 9, 0];
    let target = 16;
    
    println!("Array: {:?}", nums);
    println!("Target: {}", target);
    
    // Find first pair
    if let Some((i, j)) = two_sum_hashmap(&nums, target) {
        println!("Indices: [{}, {}] -> {} + {} = {}", 
                 i, j, nums[i], nums[j], target);
    }
    
    // Find all pairs
    let all_pairs = two_sum_all_pairs(&nums, target);
    println!("\nAll pairs:");
    for (i, j) in all_pairs {
        println!("  [{}, {}] -> {} + {} = {}", i, j, nums[i], nums[j], target);
    }
}
```

**Key Concepts:**
- `HashMap` for O(n) lookup
- `enumerate()` for index-value pairs
- Pattern matching with `if let`
- Returning `Option<T>` for nullable results

---

### 1.4 Merge Two Sorted Arrays

**Problem:** Merge two sorted arrays into one sorted array.

```rust
fn merge_sorted_arrays(arr1: &[i32], arr2: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(arr1.len() + arr2.len());
    let (mut i, mut j) = (0, 0);
    
    while i < arr1.len() && j < arr2.len() {
        if arr1[i] <= arr2[j] {
            result.push(arr1[i]);
            i += 1;
        } else {
            result.push(arr2[j]);
            j += 1;
        }
    }
    
    // Add remaining elements
    result.extend_from_slice(&arr1[i..]);
    result.extend_from_slice(&arr2[j..]);
    
    result
}

// Using Rust iterator approach
fn merge_sorted_arrays_iter(arr1: &[i32], arr2: &[i32]) -> Vec<i32> {
    let mut merged: Vec<i32> = arr1.iter()
        .chain(arr2.iter())
        .copied()
        .collect();
    merged.sort();
    merged
}

fn main() {
    let arr1 = vec![1, 3, 5, 7];
    let arr2 = vec![2, 4, 6, 8];
    
    let result = merge_sorted_arrays(&arr1, &arr2);
    println!("Merged: {:?}", result);
    
    let result_iter = merge_sorted_arrays_iter(&arr1, &arr2);
    println!("Merged (iter): {:?}", result_iter);
}
```

**Key Concepts:**
- Two-pointer technique
- `Vec::with_capacity()` for optimization
- `extend_from_slice()` for efficient appending
- `chain()` for iterator concatenation

---

## 2. String Manipulation

### 2.1 Reverse a String

**Problem:** Reverse a given string in multiple ways.

**Java Reference:** `ReverseGivenString.java`

```rust
// Method 1: Using built-in methods
fn reverse_string_builtin(s: &str) -> String {
    s.chars().rev().collect()
}

// Method 2: Manual approach with indices
fn reverse_string_manual(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut reversed = String::with_capacity(s.len());
    
    for i in (0..chars.len()).rev() {
        reversed.push(chars[i]);
    }
    
    reversed
}

// Method 3: Using bytes (for ASCII)
fn reverse_string_bytes(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut reversed = Vec::with_capacity(bytes.len());
    
    for i in (0..bytes.len()).rev() {
        reversed.push(bytes[i]);
    }
    
    String::from_utf8(reversed).unwrap()
}

// Method 4: Iterator-based with range
fn reverse_string_iter(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    (0..chars.len())
        .rev()
        .map(|i| chars[i])
        .collect()
}

fn main() {
    let text = "Hello Rust";
    
    println!("Original: {}", text);
    println!("Reversed (builtin): {}", reverse_string_builtin(text));
    println!("Reversed (manual): {}", reverse_string_manual(text));
    println!("Reversed (bytes): {}", reverse_string_bytes(text));
    println!("Reversed (iter): {}", reverse_string_iter(text));
}
```

**Key Concepts:**
- `chars()` vs `bytes()` - Unicode handling
- `rev()` iterator adapter
- `collect()` for building collections
- UTF-8 safety with `String::from_utf8()`

---

### 2.2 Check if String is Palindrome

**Problem:** Determine if a string reads the same forwards and backwards.

**Java Reference:** `isPalindromeCheck.java`

```rust
// Method 1: Two-pointer approach (most efficient)
fn is_palindrome_two_pointer(s: &str) -> bool {
    let s = s.to_lowercase();
    let chars: Vec<char> = s.chars().collect();
    
    let mut left = 0;
    let mut right = chars.len() - 1;
    
    while left < right {
        if chars[left] != chars[right] {
            return false;
        }
        left += 1;
        right -= 1;
    }
    
    true
}

// Method 2: Reverse and compare
fn is_palindrome_reverse(s: &str) -> bool {
    let s = s.to_lowercase();
    let reversed: String = s.chars().rev().collect();
    s == reversed
}

// Method 3: Using iterators (functional approach)
fn is_palindrome_iter(s: &str) -> bool {
    let s = s.to_lowercase();
    let chars: Vec<char> = s.chars().collect();
    
    chars.iter().zip(chars.iter().rev()).all(|(a, b)| a == b)
}

// Ignore non-alphanumeric characters
fn is_palindrome_alphanumeric(s: &str) -> bool {
    let cleaned: String = s.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    
    cleaned == cleaned.chars().rev().collect::<String>()
}

fn main() {
    let test_cases = vec![
        "racecar",
        "hello",
        "A man, a plan, a canal: Panama",
        "abccba",
        "abcba",
    ];
    
    for test in test_cases {
        println!("'{}' is palindrome: {}", 
                 test, 
                 is_palindrome_two_pointer(test));
        println!("  (ignoring non-alphanumeric): {}", 
                 is_palindrome_alphanumeric(test));
    }
}
```

**Key Concepts:**
- Two-pointer technique for O(n/2) efficiency
- `to_lowercase()` for case-insensitive comparison
- `zip()` for parallel iteration
- `all()` for universal quantification
- `filter()` for selective processing

---

### 2.3 Check if Two Strings are Anagrams

**Problem:** Determine if two strings contain the same characters with the same frequencies.

**Java Reference:** `AnagramCheck.java`

```rust
use std::collections::HashMap;

// Method 1: Sort and compare
fn is_anagram_sort(s1: &str, s2: &str) -> bool {
    let mut chars1: Vec<char> = s1.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_lowercase().next().unwrap())
        .collect();
    
    let mut chars2: Vec<char> = s2.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_lowercase().next().unwrap())
        .collect();
    
    if chars1.len() != chars2.len() {
        return false;
    }
    
    chars1.sort();
    chars2.sort();
    
    chars1 == chars2
}

// Method 2: Using HashMap (frequency count)
fn is_anagram_hashmap(s1: &str, s2: &str) -> bool {
    let clean1: String = s1.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_lowercase().next().unwrap())
        .collect();
    
    let clean2: String = s2.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_lowercase().next().unwrap())
        .collect();
    
    if clean1.len() != clean2.len() {
        return false;
    }
    
    let mut map1 = HashMap::new();
    let mut map2 = HashMap::new();
    
    for c in clean1.chars() {
        *map1.entry(c).or_insert(0) += 1;
    }
    
    for c in clean2.chars() {
        *map2.entry(c).or_insert(0) += 1;
    }
    
    map1 == map2
}

// Method 3: Single HashMap (space optimized)
fn is_anagram_single_map(s1: &str, s2: &str) -> bool {
    let clean1: String = s1.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_lowercase())
        .collect();
    
    let clean2: String = s2.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_lowercase())
        .collect();
    
    if clean1.len() != clean2.len() {
        return false;
    }
    
    let mut counts = HashMap::new();
    
    for c in clean1.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    
    for c in clean2.chars() {
        let count = counts.entry(c).or_insert(0);
        *count -= 1;
        if *count < 0 {
            return false;
        }
    }
    
    counts.values().all(|&count| count == 0)
}

fn main() {
    let pairs = vec![
        ("listen", "silent"),
        ("hello", "world"),
        ("list en", "silent"), // with space
        ("The Morse Code", "Here come dots"),
    ];
    
    for (s1, s2) in pairs {
        println!("'{}' and '{}' are anagrams: {}", 
                 s1, s2, is_anagram_sort(s1, s2));
    }
}
```

**Key Concepts:**
- `filter()` for removing whitespace
- `flat_map()` for flattening iterators
- `HashMap` with `entry().or_insert()`
- Mutable reference with `*` for dereferencing

---

### 2.4 First Non-Repeating Character

**Problem:** Find the first character that appears only once in a string.

**Java Reference:** `FirstNonRepeatedCharacterInString.java`

```rust
use std::collections::HashMap;

// Method 1: Using HashMap
fn first_non_repeating_char(s: &str) -> Option<char> {
    let mut counts = HashMap::new();
    
    // Count occurrences
    for c in s.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    
    // Find first with count == 1
    s.chars().find(|c| counts.get(c) == Some(&1))
}

// Method 2: Using array (for ASCII only)
fn first_non_repeating_char_ascii(s: &str) -> Option<char> {
    let mut counts = [0; 256];
    
    // Count occurrences
    for byte in s.bytes() {
        counts[byte as usize] += 1;
    }
    
    // Find first with count == 1
    s.chars().find(|&c| counts[c as usize] == 1)
}

// Method 3: Functional approach with iterator
fn first_non_repeating_char_functional(s: &str) -> Option<char> {
    let chars: Vec<char> = s.chars().collect();
    
    chars.iter()
        .find(|&&c| chars.iter().filter(|&&x| x == c).count() == 1)
        .copied()
}

fn main() {
    let test_cases = vec![
        "Welcome to java world",
        "aabbccddeeff",
        "swiss",
        "hello",
    ];
    
    for test in test_cases {
        match first_non_repeating_char(test) {
            Some(c) => println!("'{}' -> first non-repeating: '{}'", test, c),
            None => println!("'{}' -> no non-repeating character", test),
        }
    }
}
```

**Key Concepts:**
- `find()` for searching with predicate
- Pattern matching with `Option<T>`
- `HashMap` vs array for character counting
- `copied()` to convert `&char` to `char`

---

### 2.5 Reverse Words in a String

**Problem:** Reverse the order of words in a string.

```rust
// Method 1: Simple split and reverse
fn reverse_words(s: &str) -> String {
    s.split_whitespace()
        .rev()
        .collect::<Vec<&str>>()
        .join(" ")
}

// Method 2: Reverse each word individually
fn reverse_each_word(s: &str) -> String {
    s.split_whitespace()
        .map(|word| word.chars().rev().collect::<String>())
        .collect::<Vec<String>>()
        .join(" ")
}

// Method 3: Reverse word order and preserve original spacing
fn reverse_words_preserve_spacing(s: &str) -> String {
    let words: Vec<&str> = s.split(' ').collect();
    words.iter().rev().map(|&w| w).collect::<Vec<&str>>().join(" ")
}

fn main() {
    let text = "Hello Rust Programming";
    
    println!("Original: {}", text);
    println!("Reversed words: {}", reverse_words(text));
    println!("Each word reversed: {}", reverse_each_word(text));
    
    let text_with_spaces = "the java, developer jobs";
    println!("\nOriginal: {}", text_with_spaces);
    println!("Reversed: {}", reverse_words(text_with_spaces));
}
```

---

## 3. HashMap & Frequency Counting

### 3.1 Character Frequency Count

**Problem:** Count the frequency of each character in a string.

**Java Reference:** `CountCharacterFrequencyHashMap.java`

```rust
use std::collections::HashMap;

fn character_frequency(s: &str) -> HashMap<char, usize> {
    let mut freq_map = HashMap::new();
    
    for c in s.chars() {
        *freq_map.entry(c).or_insert(0) += 1;
    }
    
    freq_map
}

// Using fold (functional approach)
fn character_frequency_fold(s: &str) -> HashMap<char, usize> {
    s.chars().fold(HashMap::new(), |mut map, c| {
        *map.entry(c).or_insert(0) += 1;
        map
    })
}

// Get sorted frequency
fn character_frequency_sorted(s: &str) -> Vec<(char, usize)> {
    let freq = character_frequency(s);
    let mut freq_vec: Vec<(char, usize)> = freq.into_iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by frequency descending
    freq_vec
}

fn main() {
    let text = "JavaSpringHibernateJPASAOPRESTAWS";
    
    let freq = character_frequency(text);
    println!("Character frequencies:");
    for (c, count) in &freq {
        println!("  '{}' : {}", c, count);
    }
    
    println!("\nSorted by frequency:");
    let sorted = character_frequency_sorted(text);
    for (c, count) in sorted.iter().take(5) {
        println!("  '{}' : {}", c, count);
    }
}
```

**Key Concepts:**
- `entry().or_insert()` pattern
- `fold()` for accumulation
- `into_iter()` vs `iter()`
- Custom sorting with closures

---

### 3.2 Find Duplicate Characters

**Problem:** Find all characters that appear more than once in a string.

```rust
use std::collections::HashMap;

fn find_duplicates(s: &str) -> Vec<char> {
    let mut freq_map = HashMap::new();
    
    for c in s.chars() {
        *freq_map.entry(c).or_insert(0) += 1;
    }
    
    freq_map.into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(c, _)| c)
        .collect()
}

// Find first repeated character
fn first_repeated_char(s: &str) -> Option<char> {
    let mut seen = HashMap::new();
    
    for c in s.chars() {
        if seen.contains_key(&c) {
            return Some(c);
        }
        seen.insert(c, true);
    }
    
    None
}

// Find all non-repeated characters
fn find_non_repeated(s: &str) -> Vec<char> {
    let mut freq_map = HashMap::new();
    
    for c in s.chars() {
        *freq_map.entry(c).or_insert(0) += 1;
    }
    
    freq_map.into_iter()
        .filter(|(_, count)| *count == 1)
        .map(|(c, _)| c)
        .collect()
}

fn main() {
    let text = "programming";
    
    println!("Text: {}", text);
    println!("Duplicates: {:?}", find_duplicates(text));
    println!("First repeated: {:?}", first_repeated_char(text));
    println!("Non-repeated: {:?}", find_non_repeated(text));
}
```

---

### 3.3 Group Anagrams

**Problem:** Group strings that are anagrams of each other.

**Java Reference:** `GroupAnagrams.java`

```rust
use std::collections::HashMap;

fn group_anagrams(words: Vec<&str>) -> Vec<Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    
    for word in words {
        // Create sorted key
        let mut chars: Vec<char> = word.chars().collect();
        chars.sort();
        let key: String = chars.into_iter().collect();
        
        // Add to group
        map.entry(key)
            .or_insert_with(Vec::new)
            .push(word.to_string());
    }
    
    map.into_values().collect()
}

fn main() {
    let words = vec!["eat", "tea", "tan", "ate", "nat", "bat"];
    
    let groups = group_anagrams(words);
    
    println!("Anagram groups:");
    for (i, group) in groups.iter().enumerate() {
        println!("  Group {}: {:?}", i + 1, group);
    }
}
```

**Expected Output:**
```
Anagram groups:
  Group 1: ["eat", "tea", "ate"]
  Group 2: ["tan", "nat"]
  Group 3: ["bat"]
```

---

## 4. Sorting Algorithms

### 4.1 Bubble Sort

**Problem:** Implement bubble sort algorithm.

**Java Reference:** `BubbleSort.java`

```rust
fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();
    
    for i in 0..n - 1 {
        let mut swapped = false;
        
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                // Swap
                arr.swap(j, j + 1);
                swapped = true;
            }
        }
        
        // Optimization: break if no swaps occurred
        if !swapped {
            break;
        }
    }
}

// Generic bubble sort
fn bubble_sort_generic<T: Ord>(arr: &mut [T]) {
    let n = arr.len();
    
    for i in 0..n - 1 {
        let mut swapped = false;
        
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }
        
        if !swapped {
            break;
        }
    }
}

fn main() {
    let mut arr = vec![5, 2, 8, 12, 1, 6];
    
    println!("Before sorting: {:?}", arr);
    bubble_sort(&mut arr);
    println!("After sorting: {:?}", arr);
    
    // Generic version with strings
    let mut strings = vec!["rust", "java", "python", "go"];
    bubble_sort_generic(&mut strings);
    println!("Sorted strings: {:?}", strings);
}
```

**Key Concepts:**
- Mutable slices with `&mut [T]`
- `swap()` method for in-place swapping
- Generic functions with trait bounds
- Time complexity: O(n²), Space: O(1)

---

### 4.2 Binary Search

**Problem:** Implement binary search on a sorted array.

**Java Reference:** `BinarySearch.java`

```rust
// Iterative approach
fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len();
    
    while left < right {
        let mid = left + (right - left) / 2;
        
        match arr[mid].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => left = mid + 1,
            std::cmp::Ordering::Greater => right = mid,
        }
    }
    
    None
}

// Recursive approach
fn binary_search_recursive(arr: &[i32], target: i32, left: usize, right: usize) -> Option<usize> {
    if left >= right {
        return None;
    }
    
    let mid = left + (right - left) / 2;
    
    match arr[mid].cmp(&target) {
        std::cmp::Ordering::Equal => Some(mid),
        std::cmp::Ordering::Less => binary_search_recursive(arr, target, mid + 1, right),
        std::cmp::Ordering::Greater => binary_search_recursive(arr, target, left, mid),
    }
}

// Using standard library
fn binary_search_std(arr: &[i32], target: i32) -> Result<usize, usize> {
    arr.binary_search(&target)
}

fn main() {
    let arr = vec![1, 3, 5, 7, 9, 11, 13, 15];
    let target = 7;
    
    match binary_search(&arr, target) {
        Some(index) => println!("Found {} at index {}", target, index),
        None => println!("{} not found", target),
    }
    
    // Standard library version
    match arr.binary_search(&target) {
        Ok(index) => println!("Found at index {} (std)", index),
        Err(index) => println!("Not found, would insert at {} (std)", index),
    }
}
```

**Key Concepts:**
- `cmp()` for three-way comparison
- Recursive vs iterative approaches
- `Result<T, E>` for standard library version
- Time complexity: O(log n)

---

## 5. Two Pointers & Sliding Window

### 5.1 Remove Duplicates from Sorted Array

**Problem:** Remove duplicates from a sorted array in-place.

```rust
fn remove_duplicates(nums: &mut Vec<i32>) -> usize {
    if nums.is_empty() {
        return 0;
    }
    
    let mut write_index = 1;
    
    for read_index in 1..nums.len() {
        if nums[read_index] != nums[read_index - 1] {
            nums[write_index] = nums[read_index];
            write_index += 1;
        }
    }
    
    write_index
}

// Using dedup (simpler but requires ownership)
fn remove_duplicates_dedup(nums: &mut Vec<i32>) {
    nums.dedup();
}

fn main() {
    let mut nums = vec![1, 1, 2, 2, 3, 4, 4, 5];
    println!("Original: {:?}", nums);
    
    let len = remove_duplicates(&mut nums);
    println!("After removing duplicates: {:?}", &nums[..len]);
    
    let mut nums2 = vec![1, 1, 2, 2, 3, 4, 4, 5];
    nums2.dedup();
    println!("Using dedup: {:?}", nums2);
}
```

---

### 5.2 Move Zeros to End

**Problem:** Move all zeros in an array to the end while maintaining order of non-zero elements.

**Java Reference:** `MoveZeros.java`

```rust
fn move_zeros(nums: &mut [i32]) {
    let mut write_pos = 0;
    
    // Move all non-zero elements to the front
    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums[write_pos] = nums[i];
            write_pos += 1;
        }
    }
    
    // Fill remaining positions with zeros
    for i in write_pos..nums.len() {
        nums[i] = 0;
    }
}

// Swap approach (alternative)
fn move_zeros_swap(nums: &mut [i32]) {
    let mut write_pos = 0;
    
    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums.swap(i, write_pos);
            write_pos += 1;
        }
    }
}

fn main() {
    let mut nums = vec![0, 1, 0, 3, 12];
    println!("Before: {:?}", nums);
    
    move_zeros(&mut nums);
    println!("After: {:?}", nums);
    
    let mut nums2 = vec![0, 1, 0, 3, 12];
    move_zeros_swap(&mut nums2);
    println!("After (swap): {:?}", nums2);
}
```

---

### 5.3 Container With Most Water

**Problem:** Find two lines that together with x-axis forms a container that holds the most water.

```rust
fn max_area(height: &[i32]) -> i32 {
    let mut max_area = 0;
    let mut left = 0;
    let mut right = height.len() - 1;
    
    while left < right {
        let width = (right - left) as i32;
        let current_height = height[left].min(height[right]);
        let area = width * current_height;
        
        max_area = max_area.max(area);
        
        // Move pointer with smaller height
        if height[left] < height[right] {
            left += 1;
        } else {
            right -= 1;
        }
    }
    
    max_area
}

fn main() {
    let heights = vec![1, 8, 6, 2, 5, 4, 8, 3, 7];
    println!("Heights: {:?}", heights);
    println!("Max area: {}", max_area(&heights));
}
```

---

## 6. Stack & Queue Problems

### 6.1 Valid Parentheses

**Problem:** Determine if string with brackets is valid (properly closed and nested).

**Java Reference:** `ValidParentheses.java`

```rust
use std::collections::HashMap;

fn is_valid_parentheses(s: &str) -> bool {
    let mut stack = Vec::new();
    let pairs: HashMap<char, char> = [
        (')', '('),
        (']', '['),
        ('}', '{'),
    ].iter().cloned().collect();
    
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                if stack.is_empty() {
                    return false;
                }
                let top = stack.pop().unwrap();
                if pairs.get(&c) != Some(&top) {
                    return false;
                }
            }
            _ => {} // Ignore other characters
        }
    }
    
    stack.is_empty()
}

// Alternative without HashMap
fn is_valid_parentheses_simple(s: &str) -> bool {
    let mut stack = Vec::new();
    
    for c in s.chars() {
        match c {
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            ')' | ']' | '}' => {
                if stack.pop() != Some(c) {
                    return false;
                }
            }
            _ => {}
        }
    }
    
    stack.is_empty()
}

fn main() {
    let test_cases = vec![
        "()",
        "()[]{}",
        "(]",
        "([)]",
        "{[]}",
    ];
    
    for test in test_cases {
        println!("'{}' is valid: {}", test, is_valid_parentheses(test));
    }
}
```

**Key Concepts:**
- Using `Vec` as a stack
- Pattern matching for multiple cases
- HashMap for bracket pairs
- Stack operations: `push()`, `pop()`, `is_empty()`

---

### 6.2 Implement Stack Using Array

**Problem:** Implement a stack data structure.

```rust
struct Stack<T> {
    items: Vec<T>,
    capacity: usize,
}

impl<T> Stack<T> {
    fn new(capacity: usize) -> Self {
        Stack {
            items: Vec::with_capacity(capacity),
            capacity,
        }
    }
    
    fn push(&mut self, item: T) -> Result<(), &'static str> {
        if self.items.len() >= self.capacity {
            return Err("Stack overflow");
        }
        self.items.push(item);
        Ok(())
    }
    
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    
    fn peek(&self) -> Option<&T> {
        self.items.last()
    }
    
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    
    fn size(&self) -> usize {
        self.items.len()
    }
}

fn main() {
    let mut stack: Stack<i32> = Stack::new(5);
    
    stack.push(10).unwrap();
    stack.push(20).unwrap();
    stack.push(30).unwrap();
    
    println!("Stack size: {}", stack.size());
    println!("Top element: {:?}", stack.peek());
    
    while let Some(item) = stack.pop() {
        println!("Popped: {}", item);
    }
}
```

**Key Concepts:**
- Generic struct with `<T>`
- `impl` block for methods
- `Result<T, E>` for error handling
- Lifetime considerations with references

---

## 7. Iterator & Functional Programming

### 7.1 Filter, Map, Reduce Pattern

**Problem:** Demonstrate functional programming patterns in Rust.

```rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    // Filter: Get even numbers
    let evens: Vec<i32> = numbers.iter()
        .filter(|&&x| x % 2 == 0)
        .copied()
        .collect();
    println!("Even numbers: {:?}", evens);
    
    // Map: Square all numbers
    let squares: Vec<i32> = numbers.iter()
        .map(|&x| x * x)
        .collect();
    println!("Squares: {:?}", squares);
    
    // Reduce: Sum all numbers
    let sum: i32 = numbers.iter().sum();
    println!("Sum: {}", sum);
    
    // Combine: Sum of squares of even numbers
    let sum_of_even_squares: i32 = numbers.iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * x)
        .sum();
    println!("Sum of even squares: {}", sum_of_even_squares);
    
    // Find maximum
    let max = numbers.iter().max();
    println!("Maximum: {:?}", max);
    
    // Custom fold (reduce)
    let product = numbers.iter().fold(1, |acc, &x| acc * x);
    println!("Product: {}", product);
}
```

---

### 7.2 FlatMap and Chain

**Problem:** Work with nested structures and combine iterators.

```rust
fn main() {
    // FlatMap example
    let words = vec!["hello", "world"];
    let chars: Vec<char> = words.iter()
        .flat_map(|s| s.chars())
        .collect();
    println!("All characters: {:?}", chars);
    
    // Chain example
    let arr1 = vec![1, 2, 3];
    let arr2 = vec![4, 5, 6];
    let combined: Vec<i32> = arr1.iter()
        .chain(arr2.iter())
        .copied()
        .collect();
    println!("Combined: {:?}", combined);
    
    // Nested vectors
    let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
    let flattened: Vec<i32> = nested.iter()
        .flat_map(|v| v.iter())
        .copied()
        .collect();
    println!("Flattened: {:?}", flattened);
}
```

---

### 7.3 Collect into Different Collections

**Problem:** Convert iterators into various collection types.

```rust
use std::collections::{HashMap, HashSet, BTreeMap};

fn main() {
    let numbers = vec![1, 2, 3, 2, 1, 4, 5, 4];
    
    // Into HashSet (removes duplicates)
    let unique: HashSet<i32> = numbers.iter().copied().collect();
    println!("Unique numbers: {:?}", unique);
    
    // Into HashMap
    let pairs = vec![("a", 1), ("b", 2), ("c", 3)];
    let map: HashMap<&str, i32> = pairs.into_iter().collect();
    println!("HashMap: {:?}", map);
    
    // Into String
    let chars = vec!['H', 'e', 'l', 'l', 'o'];
    let word: String = chars.into_iter().collect();
    println!("String: {}", word);
    
    // Into Result (collect with error handling)
    let strings = vec!["1", "2", "3", "4"];
    let parsed: Result<Vec<i32>, _> = strings.iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("Parsed: {:?}", parsed);
}
```

---

## 8. Advanced Problems - Part 1

### 8.1 Convert List to Map

**Problem:** Convert a list of objects to a HashMap based on a key field.

**Java Reference:** `ConvertListToMap.java`

```rust
use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone)]
struct Task {
    cost: f64,
    active: bool,
    priority: Priority,
}

impl Task {
    fn new(cost: f64, active: bool, priority: Priority) -> Self {
        Task { cost, active, priority }
    }
}

// Convert Vec<Task> to HashMap<Priority, Task>
fn list_to_map(tasks: Vec<Task>) -> HashMap<String, Task> {
    tasks.into_iter()
        .map(|task| {
            let key = format!("{:?}", task.priority);
            (key, task)
        })
        .collect()
}

// Using enum as key
fn list_to_map_enum_key(tasks: Vec<Task>) -> HashMap<Priority, Task> {
    // Note: Priority needs to implement Hash and Eq
    tasks.into_iter()
        .map(|task| {
            let priority = task.priority.clone();
            (priority, task)
        })
        .collect()
}

fn main() {
    let tasks = vec![
        Task::new(400.0, true, Priority::High),
        Task::new(50.0, true, Priority::Medium),
        Task::new(30.0, false, Priority::Low),
    ];
    
    let task_map = list_to_map(tasks);
    
    println!("Task Map:");
    for (priority, task) in &task_map {
        println!("{} -> Cost: {}, Active: {}", 
                 priority, task.cost, task.active);
    }
}
```

**For enum as HashMap key, implement Hash and Eq:**

```rust
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Priority {
    High,
    Medium,
    Low,
}

impl Hash for Priority {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Priority::High => 0.hash(state),
            Priority::Medium => 1.hash(state),
            Priority::Low => 2.hash(state),
        }
    }
}

#[derive(Debug, Clone)]
struct Task {
    cost: f64,
    active: bool,
    priority: Priority,
}

fn list_to_map(tasks: Vec<Task>) -> HashMap<Priority, Task> {
    tasks.into_iter()
        .map(|task| {
            let priority = task.priority.clone();
            (priority, task)
        })
        .collect()
}

fn main() {
    let tasks = vec![
        Task { cost: 400.0, active: true, priority: Priority::High },
        Task { cost: 50.0, active: true, priority: Priority::Medium },
        Task { cost: 30.0, active: false, priority: Priority::Low },
    ];
    
    let task_map = list_to_map(tasks);
    
    for (priority, task) in &task_map {
        println!("{:?} -> Cost: ${}, Active: {}", 
                 priority, task.cost, task.active);
    }
}
```

**Key Concepts:**
- `Hash` and `Eq` traits for custom types as keys
- `into_iter()` for taking ownership
- `collect()` to build HashMap from iterator

---

### 8.2 Sort Map by Value

**Problem:** Sort a HashMap by its values in ascending or descending order.

**Java Reference:** `SortMapObjectByValue.java`, `SortMapByValueDesc.java`

```rust
use std::collections::HashMap;

// Sort HashMap by value (ascending)
fn sort_map_by_value_asc(map: &HashMap<String, i32>) -> Vec<(&String, &i32)> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));
    entries
}

// Sort HashMap by value (descending)
fn sort_map_by_value_desc(map: &HashMap<String, i32>) -> Vec<(&String, &i32)> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1));
    entries
}

// Sort by value, then by key (multi-field sort)
/**
let mut entries: Vec<_> = map.iter().collect();
The compiler does this reasoning:

map.iter() gives Iterator<Item = (&String, &i32)>
.collect() gathers into some collection
You specified Vec<_> (a Vec of something)
The return type says Vec<(&String, &i32)>
Therefore: _ must be (&String, &i32)
It's equivalent to writing:

rust

let mut entries: Vec<(&String, &i32)> = map.iter().collect();
**/
fn sort_map_multi_field(map: &HashMap<String, i32>) -> Vec<(&String, &i32)> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| {
        // First by value (descending)
        match b.1.cmp(a.1) {
            std::cmp::Ordering::Equal => {
                // Then by key (ascending) if values are equal
                a.0.cmp(b.0)
            }
            other => other,
        }
    });
    entries
}

// Sort map with list values by list length
fn sort_map_by_list_length(map: &HashMap<i32, Vec<String>>) -> Vec<(&i32, &Vec<String>)> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| a.1.len().cmp(&b.1.len()));
    entries
}

fn main() {
    // Example 1: Sort by salary
    let mut employee_salary = HashMap::new();
    employee_salary.insert("Abhimanyu".to_string(), 90000);
    employee_salary.insert("Rahul".to_string(), 120000);
    employee_salary.insert("Sneha".to_string(), 75000);
    employee_salary.insert("Vikram".to_string(), 150000);
    employee_salary.insert("Anita".to_string(), 110000);
    
    println!("=== Sort by Salary (Descending) ===");
    let sorted = sort_map_by_value_desc(&employee_salary);
    for (name, salary) in sorted {
        println!("{} -> ${}", name, salary);
    }
    
    println!("\n=== Sort by Salary (Multi-field) ===");
    let sorted_multi = sort_map_multi_field(&employee_salary);
    for (name, salary) in sorted_multi {
        println!("{} -> ${}", name, salary);
    }
    
    // Example 2: Sort by list length
    let mut map_with_lists: HashMap<i32, Vec<String>> = HashMap::new();
    map_with_lists.insert(1, vec!["Banana".to_string(), "Apple".to_string()]);
    map_with_lists.insert(2, vec!["Dog".to_string(), "Cat".to_string(), "Elephant".to_string()]);
    map_with_lists.insert(3, vec!["Amplifier".to_string()]);
    map_with_lists.insert(4, vec!["Fish".to_string()]);
    
    println!("\n=== Sort by List Length ===");
    let sorted_lists = sort_map_by_list_length(&map_with_lists);
    for (key, value) in sorted_lists {
        println!("Key: {}, Value: {:?}, Length: {}", key, value, value.len());
    }
}
```

**Using BTreeMap for automatic sorting:**

```rust
use std::collections::BTreeMap;

fn main() {
    let mut sorted_map = BTreeMap::new();
    sorted_map.insert("Vikram", 150000);
    sorted_map.insert("Rahul", 120000);
    sorted_map.insert("Anita", 110000);
    sorted_map.insert("Abhimanyu", 90000);
    
    println!("BTreeMap (automatically sorted by key):");
    for (name, salary) in &sorted_map {
        println!("{} -> ${}", name, salary);
    }
}
```

**Key Concepts:**
- `Vec::sort_by()` for custom sorting
- Multi-field comparison with `match`
- `BTreeMap` for automatic key-based sorting
- Borrowing vs ownership in sorting

---

### 8.3 Find Nth Highest Salary

**Problem:** Find employees with the Nth highest salary.

**Java Reference:** `FindNthHighestSalary.java`

```rust
use std::collections::{HashMap, BTreeMap};
use std::cmp::Reverse;

// Method 1: Using Vec and sorting
fn nth_highest_salary(salaries: &HashMap<String, f64>, n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    
    // Group by salary
    let mut salary_groups: HashMap<i64, Vec<String>> = HashMap::new();
    
    for (name, &salary) in salaries {
        let salary_key = (salary * 100.0) as i64; // Handle floating point
        salary_groups.entry(salary_key)
            .or_insert_with(Vec::new)
            .push(name.clone());
    }
    
    // Sort salaries in descending order
    let mut sorted_salaries: Vec<_> = salary_groups.keys().collect();
    sorted_salaries.sort_by(|a, b| b.cmp(a));
    
    // Get nth highest
    if n > sorted_salaries.len() {
        return Vec::new();
    }
    
    salary_groups.get(sorted_salaries[n - 1])
        .cloned()
        .unwrap_or_default()
}

// Method 2: Using BTreeMap (optimized)
fn nth_highest_salary_btree(salaries: &HashMap<String, f64>, n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    
    // Use BTreeMap with Reverse for descending order
    let mut sorted_map: BTreeMap<Reverse<i64>, Vec<String>> = BTreeMap::new();
    
    for (name, &salary) in salaries {
        let salary_key = Reverse((salary * 100.0) as i64);
        sorted_map.entry(salary_key)
            .or_insert_with(Vec::new)
            .push(name.clone());
    }
    
    // Skip to nth element
    sorted_map.values()
        .nth(n - 1)
        .cloned()
        .unwrap_or_default()
}

fn main() {
    let mut employee_salaries = HashMap::new();
    employee_salaries.insert("John".to_string(), 20000.0);
    employee_salaries.insert("David".to_string(), 35000.0);
    employee_salaries.insert("Michael".to_string(), 45000.0);
    employee_salaries.insert("Robert".to_string(), 35000.0);
    employee_salaries.insert("Kevin".to_string(), 50000.0);
    employee_salaries.insert("Daniel".to_string(), 45000.0);
    
    println!("Employee Salaries: {:?}\n", employee_salaries);
    
    // Find 2nd highest
    let second_highest = nth_highest_salary(&employee_salaries, 2);
    println!("2nd Highest Salary Employees: {:?}", second_highest);
    
    // Find 3rd highest
    let third_highest = nth_highest_salary_btree(&employee_salaries, 3);
    println!("3rd Highest Salary Employees: {:?}", third_highest);
}
```

**Key Concepts:**
- Grouping by value
- `BTreeMap` with `Reverse` for descending order
- `nth()` for accessing specific position
- Handling floating-point as integer keys

---

### 8.4 Rotate Array N Times

**Problem:** Rotate array right by N positions (even when N > array length).

**Java Reference:** `RotateIntArrayNTimesEvenWhenNisLargerThanTheLengthOfTheArray.java`

```rust
// In-place rotation using reverse technique
fn rotate_array(arr: &mut [i32], mut n: i32) {
    let len = arr.len();
    
    if len == 0 || n % len as i32 == 0 {
        return;
    }
    
    // Normalize n
    n = n % len as i32;
    if n < 0 {
        n += len as i32;
    }
    
    let n = n as usize;
    
    // Three-step reverse
    reverse(arr, 0, len - 1);      // Reverse entire array
    reverse(arr, 0, n - 1);        // Reverse first n elements
    reverse(arr, n, len - 1);      // Reverse remaining elements
}

fn reverse(arr: &mut [i32], mut start: usize, mut end: usize) {
    while start < end {
        arr.swap(start, end);
        start += 1;
        end -= 1;
    }
}

// Using Vec methods (creates new array)
fn rotate_array_vec(arr: &[i32], n: usize) -> Vec<i32> {
    let len = arr.len();
    if len == 0 {
        return Vec::new();
    }
    
    let n = n % len;
    let split_point = len - n;
    
    let mut result = Vec::with_capacity(len);
    result.extend_from_slice(&arr[split_point..]);
    result.extend_from_slice(&arr[..split_point]);
    result
}

// Using rotate_right (Rust standard library)
fn rotate_array_std(arr: &mut [i32], n: usize) {
    let len = arr.len();
    if len == 0 {
        return;
    }
    arr.rotate_right(n % len);
}

fn main() {
    // Test case 1: n = 2
    let mut arr1 = vec![1, 2, 3, 4, 5];
    println!("Original: {:?}", arr1);
    rotate_array(&mut arr1, 2);
    println!("Rotated by 2: {:?}", arr1);
    
    // Test case 2: n = 7 (larger than length)
    let mut arr2 = vec![1, 2, 3, 4, 5];
    println!("\nOriginal: {:?}", arr2);
    rotate_array(&mut arr2, 7);
    println!("Rotated by 7: {:?}", arr2);
    
    // Test case 3: n = -3 (negative rotation - left rotate)
    let mut arr3 = vec![1, 2, 3, 4, 5];
    println!("\nOriginal: {:?}", arr3);
    rotate_array(&mut arr3, -3);
    println!("Rotated by -3: {:?}", arr3);
    
    // Using standard library
    let mut arr4 = vec![1, 2, 3, 4, 5];
    arr4.rotate_right(2);
    println!("\nUsing std rotate_right(2): {:?}", arr4);
}
```

**Key Concepts:**
- Three-step reverse algorithm
- Modulo for normalization
- Handling negative rotations
- `rotate_right()` and `rotate_left()` built-in methods
- Time: O(n), Space: O(1)

---

### 8.5 Maximum Sum Subarray (Kadane's Algorithm)

**Problem:** Find the maximum sum of any contiguous subarray.

**Java Reference:** `MaxSumOfConsecutiveElements.java`

```rust
// Kadane's Algorithm
fn max_subarray_sum(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 0;
    }
    
    let mut max_sum = arr[0];
    let mut current_sum = arr[0];
    
    for &num in arr.iter().skip(1) {
        current_sum = num.max(current_sum + num);
        max_sum = max_sum.max(current_sum);
    }
    
    max_sum
}

// Return sum and indices
fn max_subarray_with_indices(arr: &[i32]) -> (i32, usize, usize) {
    if arr.is_empty() {
        return (0, 0, 0);
    }
    
    let mut max_sum = arr[0];
    let mut current_sum = arr[0];
    let mut start = 0;
    let mut end = 0;
    let mut temp_start = 0;
    
    for i in 1..arr.len() {
        if arr[i] > current_sum + arr[i] {
            current_sum = arr[i];
            temp_start = i;
        } else {
            current_sum += arr[i];
        }
        
        if current_sum > max_sum {
            max_sum = current_sum;
            start = temp_start;
            end = i;
        }
    }
    
    (max_sum, start, end)
}

// Handle all negative numbers
fn max_subarray_all_negative(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 0;
    }
    
    *arr.iter().max().unwrap()
}

fn main() {
    // Test case 1: Mixed positive and negative
    let arr1 = vec![2, 3, 4, 5];
    println!("Array: {:?}", arr1);
    println!("Max sum: {}", max_subarray_sum(&arr1));
    
    // Test case 2: All negative
    let arr2 = vec![-2, -3, -1, -5];
    println!("\nArray: {:?}", arr2);
    println!("Max sum: {}", max_subarray_sum(&arr2));
    
    // Test case 3: Classic example
    let arr3 = vec![-2, 1, -3, 4, -1, 2, 1, -5, 4];
    let (sum, start, end) = max_subarray_with_indices(&arr3);
    println!("\nArray: {:?}", arr3);
    println!("Max sum: {} (from index {} to {})", sum, start, end);
    println!("Subarray: {:?}", &arr3[start..=end]);
}
```

**Key Concepts:**
- Kadane's algorithm: O(n) time, O(1) space
- Dynamic programming approach
- Handling edge cases (all negatives)
- Tracking subarray indices

---

### 8.6 Stock Buy/Sell Maximum Profit

**Problem:** Find maximum profit from buying and selling stock once.

**Java Reference:** `StockPriceFindMaxProfitIfSoldToday.java`

```rust
// Find max profit (buy once, sell once)
fn max_profit(prices: &[i32]) -> i32 {
    if prices.len() < 2 {
        return 0;
    }
    
    let mut min_price = prices[0];
    let mut max_profit = 0;
    
    for &price in prices.iter().skip(1) {
        max_profit = max_profit.max(price - min_price);
        min_price = min_price.min(price);
    }
    
    max_profit
}

// Find max profit from right to left (if sold today)
fn max_profit_from_right(prices: &[i32]) -> i32 {
    if prices.len() < 2 {
        return 0;
    }
    
    let mut max_profit = 0;
    let mut max_price = prices[prices.len() - 1];
    
    for i in (0..prices.len() - 1).rev() {
        if prices[i] > max_price {
            max_price = prices[i];
        } else {
            max_profit = max_profit.max(max_price - prices[i]);
        }
    }
    
    max_profit
}

// Find best buy and sell days
fn max_profit_with_days(prices: &[i32]) -> (i32, usize, usize) {
    if prices.len() < 2 {
        return (0, 0, 0);
    }
    
    let mut min_price = prices[0];
    let mut max_profit = 0;
    let mut buy_day = 0;
    let mut sell_day = 0;
    let mut temp_buy = 0;
    
    for (i, &price) in prices.iter().enumerate().skip(1) {
        if price - min_price > max_profit {
            max_profit = price - min_price;
            buy_day = temp_buy;
            sell_day = i;
        }
        
        if price < min_price {
            min_price = price;
            temp_buy = i;
        }
    }
    
    (max_profit, buy_day, sell_day)
}

fn main() {
    let prices = vec![2, 3, 1, 4, 5];
    
    println!("Prices: {:?}", prices);
    println!("Max profit: {}", max_profit(&prices));
    println!("Max profit (from right): {}", max_profit_from_right(&prices));
    
    let (profit, buy, sell) = max_profit_with_days(&prices);
    println!("\nBest transaction:");
    println!("  Buy on day {} at ${}", buy, prices[buy]);
    println!("  Sell on day {} at ${}", sell, prices[sell]);
    println!("  Profit: ${}", profit);
}
```

**Key Concepts:**
- Greedy algorithm approach
- Track minimum price seen so far
- Update maximum profit
- Time: O(n), Space: O(1)

---

### 8.7 Longest Common Substring

**Problem:** Find the longest common substring between two strings.

**Java Reference:** `LongestCommonSubstring.java`

```rust
fn longest_common_substring(s1: &str, s2: &str) -> String {
    let m = s1.len();
    let n = s2.len();
    
    if m == 0 || n == 0 {
        return String::new();
    }
    
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    
    // DP table
    let mut dp = vec![vec![0; n + 1]; m + 1];
    
    let mut max_length = 0;
    let mut end_index = 0;
    
    for i in 1..=m {
        for j in 1..=n {
            if s1_chars[i - 1] == s2_chars[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
                
                if dp[i][j] > max_length {
                    max_length = dp[i][j];
                    end_index = i;
                }
            } else {
                dp[i][j] = 0;
            }
        }
    }
    
    if max_length == 0 {
        return String::new();
    }
    
    // Extract substring
    s1_chars[end_index - max_length..end_index]
        .iter()
        .collect()
}

// Space-optimized version
fn longest_common_substring_optimized(s1: &str, s2: &str) -> String {
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    
    let m = s1_chars.len();
    let n = s2_chars.len();
    
    let mut max_length = 0;
    let mut end_index = 0;
    
    // Only need current and previous row
    let mut prev = vec![0; n + 1];
    let mut curr = vec![0; n + 1];
    
    for i in 1..=m {
        for j in 1..=n {
            if s1_chars[i - 1] == s2_chars[j - 1] {
                curr[j] = prev[j - 1] + 1;
                
                if curr[j] > max_length {
                    max_length = curr[j];
                    end_index = i;
                }
            } else {
                curr[j] = 0;
            }
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    
    if max_length == 0 {
        return String::new();
    }
    
    s1_chars[end_index - max_length..end_index]
        .iter()
        .collect()
}

fn main() {
    let s1 = "tiktok";
    let s2 = "ticktock";
    
    let lcs = longest_common_substring(s1, s2);
    println!("String 1: {}", s1);
    println!("String 2: {}", s2);
    println!("Longest common substring: '{}'", lcs);
    println!("Length: {}", lcs.len());
}
```

**Key Concepts:**
- Dynamic programming
- 2D DP table
- Space optimization (2 rows instead of m×n)
- Time: O(m×n), Space: O(m×n) or O(n) optimized

---

### 8.8 Longest Common Prefix (Moved from earlier)

**Problem:** Find the longest common prefix string amongst an array of strings.

**Java Reference:** `LongestCommonPrefixFromGivenStringArray.java`

```rust
fn longest_common_prefix(strs: &[String]) -> String {
    if strs.is_empty() {
        return String::new();
    }
    
    let first = &strs[0];
    
    for (i, c) in first.chars().enumerate() {
        for s in strs.iter().skip(1) {
            if i >= s.len() || s.chars().nth(i) != Some(c) {
                return first[..i].to_string();
            }
        }
    }
    
    first.clone()
}

// Alternative: using iterators
fn longest_common_prefix_iter(strs: &[String]) -> String {
    if strs.is_empty() {
        return String::new();
    }
    
    let min_len = strs.iter().map(|s| s.len()).min().unwrap_or(0);
    
    for i in 0..min_len {
        let c = strs[0].chars().nth(i).unwrap();
        if !strs.iter().all(|s| s.chars().nth(i) == Some(c)) {
            return strs[0][..i].to_string();
        }
    }
    
    strs[0][..min_len].to_string()
}

fn main() {
    let words = vec![
        "flower".to_string(),
        "flow".to_string(),
        "flight".to_string(),
    ];
    
    println!("Words: {:?}", words);
    println!("Longest common prefix: '{}'", longest_common_prefix(&words));
}
```

---

### 8.2 Fibonacci Series

**Problem:** Generate Fibonacci sequence.

**Java Reference:** `FibonacciSeries.java`

```rust
// Iterative approach
fn fibonacci_iterative(n: usize) -> Vec<u64> {
    let mut fib = Vec::new();
    let mut a = 0u64;
    let mut b = 1u64;
    
    for _ in 0..n {
        fib.push(a);
        let temp = a + b;
        a = b;
        b = temp;
    }
    
    fib
}

// Recursive approach (inefficient for large n)
fn fibonacci_recursive(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

// Using iterator
struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { curr: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.curr;
        self.curr = self.next;
        self.next = current + self.next;
        Some(current)
    }
}

fn main() {
    // Iterative
    println!("Fibonacci (first 10): {:?}", fibonacci_iterative(10));
    
    // Recursive (only for small values)
    print!("Fibonacci recursive: ");
    for i in 0..10 {
        print!("{} ", fibonacci_recursive(i));
    }
    println!();
    
    // Iterator
    let fib_iter: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("Fibonacci (iterator): {:?}", fib_iter);
}
```

**Key Concepts:**
- Custom iterator implementation
- Trait implementation: `Iterator`
- Performance considerations: memoization for large n

---

### 8.3 Factorial

**Problem:** Calculate factorial of a number.

**Java Reference:** `Factorial.java`

```rust
// Iterative
fn factorial_iterative(n: u64) -> u64 {
    (1..=n).product()
}

// Recursive
fn factorial_recursive(n: u64) -> u64 {
    match n {
        0 | 1 => 1,
        _ => n * factorial_recursive(n - 1),
    }
}

// Tail recursive (optimized)
fn factorial_tail_recursive(n: u64) -> u64 {
    fn helper(n: u64, acc: u64) -> u64 {
        match n {
            0 | 1 => acc,
            _ => helper(n - 1, acc * n),
        }
    }
    helper(n, 1)
}

fn main() {
    let n = 10;
    
    println!("{}! (iterative) = {}", n, factorial_iterative(n));
    println!("{}! (recursive) = {}", n, factorial_recursive(n));
    println!("{}! (tail recursive) = {}", n, factorial_tail_recursive(n));
}
```

---

### 8.4 Prime Number Check

**Problem:** Determine if a number is prime.

**Java Reference:** `FindGivenNumberIsPrimeOrNot.java`

```rust
fn is_prime(n: u64) -> bool {
    if n <= 1 {
        return false;
    }
    if n <= 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    
    let mut i = 5;
    while i * i <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    
    true
}

// Find all primes up to n (Sieve of Eratosthenes)
fn sieve_of_eratosthenes(n: usize) -> Vec<usize> {
    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    if n > 0 {
        is_prime[1] = false;
    }
    
    for i in 2..=((n as f64).sqrt() as usize) {
        if is_prime[i] {
            for j in (i * i..=n).step_by(i) {
                is_prime[j] = false;
            }
        }
    }
    
    is_prime.iter()
        .enumerate()
        .filter(|(_, &prime)| prime)
        .map(|(i, _)| i)
        .collect()
}

fn main() {
    let numbers = vec![1, 2, 17, 20, 29, 100];
    
    for n in numbers {
        println!("{} is prime: {}", n, is_prime(n));
    }
    
    println!("\nPrimes up to 50: {:?}", sieve_of_eratosthenes(50));
}
```

---

### 8.5 Run Length Encoding

**Problem:** Encode consecutive duplicate characters.

**Java Reference:** `RunLengthEncoding.java`

```rust
fn run_length_encode(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    
    let mut encoded = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut count = 1;
    
    for i in 1..chars.len() {
        if chars[i] == chars[i - 1] {
            count += 1;
        } else {
            encoded.push(chars[i - 1]);
            if count > 1 {
                encoded.push_str(&count.to_string());
            }
            count = 1;
        }
    }
    
    // Don't forget last character
    encoded.push(chars[chars.len() - 1]);
    if count > 1 {
        encoded.push_str(&count.to_string());
    }
    
    encoded
}

fn run_length_decode(s: &str) -> String {
    let mut decoded = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        
        // Check if next is a digit
        let mut count_str = String::new();
        while i < chars.len() && chars[i].is_numeric() {
            count_str.push(chars[i]);
            i += 1;
        }
        
        let count = if count_str.is_empty() {
            1
        } else {
            count_str.parse().unwrap_or(1)
        };
        
        for _ in 0..count {
            decoded.push(c);
        }
    }
    
    decoded
}

fn main() {
    let original = "aaabbccccdd";
    let encoded = run_length_encode(original);
    let decoded = run_length_decode(&encoded);
    
    println!("Original: {}", original);
    println!("Encoded: {}", encoded);
    println!("Decoded: {}", decoded);
}
```

---

## Practice Tips

### Time Complexity Cheat Sheet

| Algorithm | Best | Average | Worst | Space |
|-----------|------|---------|-------|-------|
| Bubble Sort | O(n) | O(n²) | O(n²) | O(1) |
| Binary Search | O(1) | O(log n) | O(log n) | O(1) |
| Hash Table Lookup | O(1) | O(1) | O(n) | O(n) |
| Two Pointers | O(n) | O(n) | O(n) | O(1) |

### Common Rust Patterns for Interviews

1. **Option and Result Handling**
   ```rust
   // Use ? operator for early return
   fn parse_number(s: &str) -> Result<i32, std::num::ParseIntError> {
       let num = s.parse::<i32>()?;
       Ok(num * 2)
   }
   ```

2. **Iterator Chains**
   ```rust
   let result: Vec<_> = data.iter()
       .filter(|x| x > 0)
       .map(|x| x * 2)
       .collect();
   ```

3. **HashMap Entry API**
   ```rust
   *map.entry(key).or_insert(0) += 1;
   ```

4. **Borrowing Rules**
   - One mutable reference OR multiple immutable references
   - Use `&` for borrowing, `&mut` for mutable borrowing

### Common Interview Question Categories

✅ **Arrays:** Two sum, sliding window, two pointers
✅ **Strings:** Palindrome, anagram, substring search
✅ **Hash Tables:** Frequency counting, caching
✅ **Stacks/Queues:** Valid parentheses, monotonic stack
✅ **Recursion:** Tree traversal, backtracking
✅ **Sorting:** Quick sort, merge sort, custom comparators
✅ **Searching:** Binary search, DFS, BFS

---

## Additional Resources

- **Rust Documentation:** https://doc.rust-lang.org/book/
- **Rust by Example:** https://doc.rust-lang.org/rust-by-example/
- **LeetCode Rust Solutions:** Practice on LeetCode with Rust
- **Exercism Rust Track:** https://exercism.org/tracks/rust

---

## Interview Preparation Checklist

- [ ] Understand Rust ownership, borrowing, and lifetimes
- [ ] Practice with Vec, HashMap, HashSet APIs
- [ ] Master iterator methods (map, filter, fold, collect)
- [ ] Learn pattern matching and Option/Result handling
- [ ] Study time and space complexity
- [ ] Implement common data structures (Stack, Queue, LinkedList)
- [ ] Solve 50+ coding problems on LeetCode/HackerRank
- [ ] Practice explaining your thought process

---

**Good luck with your Rust interviews! 🦀**


---

## 9. Advanced Problems - Part 2

### 9.1 Group Anagrams (Enhanced)

**Problem:** Group anagrams together from a list of strings.

**Java Reference:** `GroupingWordsThatHaveTheSameCharactersAnagrams.java`

```rust
use std::collections::HashMap;

// Method 1: Using sorted string as key
fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    
    for word in words {
        let mut chars: Vec<char> = word.chars().collect();
        chars.sort_unstable();
        let key: String = chars.into_iter().collect();
        
        map.entry(key)
            .or_insert_with(Vec::new)
            .push(word);
    }
    
    map.into_values().collect()
}

// Method 2: Using character frequency as key
fn group_anagrams_frequency(words: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<Vec<i32>, Vec<String>> = HashMap::new();
    
    for word in words {
        let mut freq = vec![0; 26];
        
        for ch in word.chars() {
            if ch.is_ascii_lowercase() {
                freq[(ch as usize) - ('a' as usize)] += 1;
            }
        }
        
        map.entry(freq)
            .or_insert_with(Vec::new)
            .push(word);
    }
    
    map.into_values().collect()
}

// Method 3: Using prime number multiplication (unique key)
fn group_anagrams_prime(words: Vec<String>) -> Vec<Vec<String>> {
    const PRIMES: [u64; 26] = [
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53,
        59, 61, 67, 71, 73, 79, 83, 89, 97, 101,
    ];
    
    let mut map: HashMap<u64, Vec<String>> = HashMap::new();
    
    for word in words {
        let mut product = 1u64;
        
        for ch in word.chars() {
            if ch.is_ascii_lowercase() {
                let index = (ch as usize) - ('a' as usize);
                product = product.saturating_mul(PRIMES[index]);
            }
        }
        
        map.entry(product)
            .or_insert_with(Vec::new)
            .push(word);
    }
    
    map.into_values().collect()
}

fn main() {
    let words = vec![
        "eat".to_string(),
        "tea".to_string(),
        "tan".to_string(),
        "ate".to_string(),
        "nat".to_string(),
        "bat".to_string(),
    ];
    
    println!("Input: {:?}\n", words);
    
    let groups = group_anagrams(words.clone());
    println!("Anagram groups (sorted key):");
    for (i, group) in groups.iter().enumerate() {
        println!("  Group {}: {:?}", i + 1, group);
    }
    
    let groups_freq = group_anagrams_frequency(words.clone());
    println!("\nAnagram groups (frequency key):");
    for (i, group) in groups_freq.iter().enumerate() {
        println!("  Group {}: {:?}", i + 1, group);
    }
}
```

**Key Concepts:**
- Three different approaches for key generation
- Sorted string, frequency array, prime product
- `into_values()` to extract HashMap values
- Time complexity varies: O(n*k log k), O(n*k), O(n*k)

---

### 9.2 Find All Permutations of String

**Problem:** Generate all permutations of a given string.

**Java Reference:** `StringPermutations.java`

```rust
// Recursive approach
fn permutations_recursive(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut result = Vec::new();
    let mut current = Vec::new();
    let mut used = vec![false; chars.len()];
    
    fn backtrack(
        chars: &[char],
        used: &mut Vec<bool>,
        current: &mut Vec<char>,
        result: &mut Vec<String>,
    ) {
        if current.len() == chars.len() {
            result.push(current.iter().collect());
            return;
        }
        
        for i in 0..chars.len() {
            if used[i] {
                continue;
            }
            
            used[i] = true;
            current.push(chars[i]);
            backtrack(chars, used, current, result);
            current.pop();
            used[i] = false;
        }
    }
    
    backtrack(&chars, &mut used, &mut current, &mut result);
    result
}

// Iterative approach (Heap's algorithm)
fn permutations_iterative(s: &str) -> Vec<String> {
    let mut chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut result = Vec::new();
    let mut c = vec![0; n];
    
    result.push(chars.iter().collect::<String>());
    
    let mut i = 0;
    while i < n {
        if c[i] < i {
            if i % 2 == 0 {
                chars.swap(0, i);
            } else {
                chars.swap(c[i], i);
            }
            
            result.push(chars.iter().collect::<String>());
            c[i] += 1;
            i = 0;
        } else {
            c[i] = 0;
            i += 1;
        }
    }
    
    result
}

// Remove duplicates from permutations
fn unique_permutations(s: &str) -> Vec<String> {
    use std::collections::HashSet;
    
    let perms = permutations_recursive(s);
    let unique: HashSet<String> = perms.into_iter().collect();
    unique.into_iter().collect()
}

fn main() {
    let text = "abc";
    
    println!("Permutations of '{}':", text);
    let perms = permutations_recursive(text);
    for (i, perm) in perms.iter().enumerate() {
        println!("{}. {}", i + 1, perm);
    }
    
    println!("\nTotal permutations: {}", perms.len());
    
    // With duplicates
    let text_dup = "aab";
    println!("\nUnique permutations of '{}':", text_dup);
    let unique_perms = unique_permutations(text_dup);
    for perm in unique_perms {
        println!("  {}", perm);
    }
}
```

**Key Concepts:**
- Backtracking algorithm
- Heap's algorithm for iteration
- HashSet for removing duplicates
- Time: O(n! * n), Space: O(n!)

---

### 9.3 Run Length Encoding/Decoding (Enhanced)

**Problem:** Compress consecutive characters into character + count format.

**Java Reference:** `RunLengthEncoding.java`

```rust
// Encode: "aaabbcccc" -> "a3b2c4"
fn run_length_encode(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    
    let chars: Vec<char> = s.chars().collect();
    let mut encoded = String::new();
    let mut count = 1;
    
    for i in 1..chars.len() {
        if chars[i] == chars[i - 1] {
            count += 1;
        } else {
            encoded.push(chars[i - 1]);
            if count > 1 {
                encoded.push_str(&count.to_string());
            }
            count = 1;
        }
    }
    
    // Don't forget last character
    encoded.push(chars[chars.len() - 1]);
    if count > 1 {
        encoded.push_str(&count.to_string());
    }
    
    encoded
}

// Decode: "a3b2c4" -> "aaabbcccc"
fn run_length_decode(s: &str) -> String {
    let mut decoded = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        let ch = chars[i];
        i += 1;
        
        // Collect digits
        let mut count_str = String::new();
        while i < chars.len() && chars[i].is_numeric() {
            count_str.push(chars[i]);
            i += 1;
        }
        
        let count = if count_str.is_empty() {
            1
        } else {
            count_str.parse().unwrap_or(1)
        };
        
        decoded.push_str(&ch.to_string().repeat(count));
    }
    
    decoded
}

// Smart encoding (only encode if it saves space)
fn run_length_encode_smart(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    
    let chars: Vec<char> = s.chars().collect();
    let mut encoded = String::new();
    let mut count = 1;
    
    for i in 1..chars.len() {
        if chars[i] == chars[i - 1] {
            count += 1;
        } else {
            // Only encode if count > 2 (saves space)
            if count > 2 {
                encoded.push(chars[i - 1]);
                encoded.push_str(&count.to_string());
            } else {
                for _ in 0..count {
                    encoded.push(chars[i - 1]);
                }
            }
            count = 1;
        }
    }
    
    // Last character
    if count > 2 {
        encoded.push(chars[chars.len() - 1]);
        encoded.push_str(&count.to_string());
    } else {
        for _ in 0..count {
            encoded.push(chars[chars.len() - 1]);
        }
    }
    
    encoded
}

fn main() {
    let original = "aaabbccccdd";
    println!("Original: {}", original);
    
    let encoded = run_length_encode(original);
    println!("Encoded: {}", encoded);
    
    let decoded = run_length_decode(&encoded);
    println!("Decoded: {}", decoded);
    
    assert_eq!(original, decoded);
    
    // Smart encoding
    let text = "aabcccdd";
    let smart_encoded = run_length_encode_smart(text);
    println!("\nSmart encoding of '{}': '{}'", text, smart_encoded);
}
```

---

### 9.4 Swap Two Numbers Without Third Variable

**Problem:** Swap two integers without using a temporary variable.

**Java Reference:** `SwapTwoIntegerWithoutThirdVariable.java`

```rust
// Method 1: Using addition/subtraction
fn swap_add_sub(a: &mut i32, b: &mut i32) {
    if a != b {
        *a = *a + *b;
        *b = *a - *b;
        *a = *a - *b;
    }
}

// Method 2: Using XOR
fn swap_xor(a: &mut i32, b: &mut i32) {
    if a != b {
        *a = *a ^ *b;
        *b = *a ^ *b;
        *a = *a ^ *b;
    }
}

// Method 3: Using multiplication/division (avoid if zeros present)
fn swap_mul_div(a: &mut i32, b: &mut i32) {
    if a != b && *a != 0 && *b != 0 {
        *a = *a * *b;
        *b = *a / *b;
        *a = *a / *b;
    }
}

// Method 4: Rust idiomatic way (using tuple)
fn swap_tuple(a: &mut i32, b: &mut i32) {
    (*a, *b) = (*b, *a);
}

// Method 5: Using std::mem::swap (best practice)
fn swap_std(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

fn main() {
    // Test Method 1
    let mut x = 10;
    let mut y = 20;
    println!("Before swap: x = {}, y = {}", x, y);
    swap_add_sub(&mut x, &mut y);
    println!("After add/sub swap: x = {}, y = {}\n", x, y);
    
    // Test Method 2
    let mut x = 10;
    let mut y = 20;
    println!("Before swap: x = {}, y = {}", x, y);
    swap_xor(&mut x, &mut y);
    println!("After XOR swap: x = {}, y = {}\n", x, y);
    
    // Test Method 4
    let mut x = 10;
    let mut y = 20;
    println!("Before swap: x = {}, y = {}", x, y);
    swap_tuple(&mut x, &mut y);
    println!("After tuple swap: x = {}, y = {}\n", x, y);
    
    // Test Method 5 (best practice in Rust)
    let mut x = 10;
    let mut y = 20;
    println!("Before swap: x = {}, y = {}", x, y);
    std::mem::swap(&mut x, &mut y);
    println!("After std::mem::swap: x = {}, y = {}", x, y);
}
```

**Key Concepts:**
- Mathematical operations (overflow concerns)
- XOR properties: `a ^ a = 0`, `a ^ 0 = a`
- Rust tuple destructuring
- `std::mem::swap` - idiomatic Rust way
- Edge cases: same variable, zero values

---

### 9.5 Excel Column Number/Title Conversion

**Problem:** Convert Excel column title to number and vice versa.

**Java Reference:** `ExcelColumnNumberLogic.java`

```rust
// Convert column title to number (A=1, Z=26, AA=27)
fn title_to_number(s: &str) -> i32 {
    let mut result = 0;
    
    for ch in s.chars() {
        if ch.is_ascii_uppercase() {
            result = result * 26 + (ch as i32 - 'A' as i32 + 1);
        }
    }
    
    result
}

// Convert column number to title
fn number_to_title(mut n: i32) -> String {
    let mut result = String::new();
    
    while n > 0 {
        n -= 1; // Adjust for 1-based indexing
        let remainder = (n % 26) as u8;
        result.push((b'A' + remainder) as char);
        n /= 26;
    }
    
    result.chars().rev().collect()
}

fn main() {
    // Title to Number
    let columns = vec!["A", "Z", "AA", "AB", "ZY", "AAA"];
    
    println!("Column Title -> Number:");
    for col in &columns {
        println!("  {} -> {}", col, title_to_number(col));
    }
    
    // Number to Title
    let numbers = vec![1, 26, 27, 28, 701, 703];
    
    println!("\nColumn Number -> Title:");
    for &num in &numbers {
        println!("  {} -> {}", num, number_to_title(num));
    }
    
    // Verify round-trip
    println!("\nRound-trip verification:");
    for &num in &numbers {
        let title = number_to_title(num);
        let back_to_num = title_to_number(&title);
        println!("  {} -> {} -> {} ✓", num, title, back_to_num);
    }
}
```

**Expected Output:**
```
Column Title -> Number:
  A -> 1
  Z -> 26
  AA -> 27
  AB -> 28
  ZY -> 701
  AAA -> 703

Column Number -> Title:
  1 -> A
  26 -> Z
  27 -> AA
  28 -> AB
  701 -> ZY
  703 -> AAA
```

**Key Concepts:**
- Base-26 number system (but 1-indexed)
- String to number: multiply by 26 and add
- Number to string: divide by 26 with adjustment
- Off-by-one handling

---

### 9.6 Digit Sum

**Problem:** Calculate sum of digits in a number.

**Java Reference:** `DigitSum.java`

```rust
// Method 1: Using modulo and division
fn digit_sum_iterative(mut n: i32) -> i32 {
    let mut sum = 0;
    n = n.abs(); // Handle negative numbers
    
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    
    sum
}

// Method 2: Using string conversion
fn digit_sum_string(n: i32) -> i32 {
    n.abs()
        .to_string()
        .chars()
        .filter_map(|c| c.to_digit(10))
        .sum::<u32>() as i32
}

// Method 3: Recursive
fn digit_sum_recursive(n: i32) -> i32 {
    let n = n.abs();
    
    if n < 10 {
        return n;
    }
    
    n % 10 + digit_sum_recursive(n / 10)
}

// Digital root (keep summing until single digit)
fn digital_root(mut n: i32) -> i32 {
    n = n.abs();
    
    while n >= 10 {
        n = digit_sum_iterative(n);
    }
    
    n
}

// Digital root (mathematical approach)
fn digital_root_formula(n: i32) -> i32 {
    let n = n.abs();
    
    if n == 0 {
        return 0;
    }
    
    if n % 9 == 0 {
        9
    } else {
        n % 9
    }
}

fn main() {
    let numbers = vec![123, 9875, -456, 0, 999];
    
    println!("Digit Sums:");
    for &num in &numbers {
        println!("  {} -> {} (iterative)", num, digit_sum_iterative(num));
        println!("       -> {} (string)", digit_sum_string(num));
        println!("       -> {} (recursive)", digit_sum_recursive(num));
    }
    
    println!("\nDigital Roots:");
    for &num in &numbers {
        let root = digital_root(num);
        let root_formula = digital_root_formula(num);
        println!("  {} -> {} (iterative), {} (formula)", 
                 num, root, root_formula);
    }
}
```

**Key Concepts:**
- Multiple approaches: iterative, recursive, string
- Digital root: special property `dr(n) = 1 + ((n-1) % 9)`
- `filter_map` for safe digit conversion
- Time complexity: O(log n) for all methods

---

### 9.7 Find Common Elements Among 3 Arrays

**Problem:** Find elements that appear in all three arrays.

**Java Reference:** `FindCommonAmong3Array.java`

```rust
use std::collections::{HashSet, HashMap};

// Method 1: Using HashSet intersection
fn find_common_three_arrays_set(arr1: &[i32], arr2: &[i32], arr3: &[i32]) -> Vec<i32> {
    let set1: HashSet<i32> = arr1.iter().copied().collect();
    let set2: HashSet<i32> = arr2.iter().copied().collect();
    let set3: HashSet<i32> = arr3.iter().copied().collect();
    
    set1.intersection(&set2)
        .copied()
        .collect::<HashSet<i32>>()
        .intersection(&set3)
        .copied()
        .collect()
}

// Method 2: Using HashMap with frequency count
fn find_common_three_arrays_map(arr1: &[i32], arr2: &[i32], arr3: &[i32]) -> Vec<i32> {
    let mut map: HashMap<i32, u8> = HashMap::new();
    
    // Mark elements from arr1
    for &num in arr1 {
        map.insert(num, 1);
    }
    
    // Increment for arr2
    for &num in arr2 {
        if let Some(count) = map.get_mut(&num) {
            if *count == 1 {
                *count = 2;
            }
        }
    }
    
    // Collect elements that appear in arr3 and have count == 2
    let mut result = Vec::new();
    for &num in arr3 {
        if let Some(&count) = map.get(&num) {
            if count == 2 {
                result.push(num);
                map.insert(num, 3); // Mark as processed
            }
        }
    }
    
    result
}

// Method 3: For sorted arrays (three pointers)
fn find_common_sorted(arr1: &[i32], arr2: &[i32], arr3: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    let (mut i, mut j, mut k) = (0, 0, 0);
    
    while i < arr1.len() && j < arr2.len() && k < arr3.len() {
        if arr1[i] == arr2[j] && arr2[j] == arr3[k] {
            result.push(arr1[i]);
            i += 1;
            j += 1;
            k += 1;
        } else if arr1[i] < arr2[j] {
            i += 1;
        } else if arr2[j] < arr3[k] {
            j += 1;
        } else {
            k += 1;
        }
    }
    
    result
}

fn main() {
    let arr1 = vec![1, 5, 10, 20, 40, 80];
    let arr2 = vec![6, 7, 20, 80, 100];
    let arr3 = vec![3, 4, 15, 20, 30, 70, 80, 120];
    
    println!("Array 1: {:?}", arr1);
    println!("Array 2: {:?}", arr2);
    println!("Array 3: {:?}", arr3);
    
    let common_set = find_common_three_arrays_set(&arr1, &arr2, &arr3);
    println!("\nCommon elements (HashSet): {:?}", common_set);
    
    let common_map = find_common_three_arrays_map(&arr1, &arr2, &arr3);
    println!("Common elements (HashMap): {:?}", common_map);
    
    // For sorted arrays
    let common_sorted = find_common_sorted(&arr1, &arr2, &arr3);
    println!("Common elements (Three pointers): {:?}", common_sorted);
}
```

**Key Concepts:**
- HashSet intersection
- HashMap frequency counting
- Three-pointer technique for sorted arrays
- Time: O(n+m+p) for HashMap, O(n+m+p) for pointers

---

### 9.8 Reverse String Keeping Special Characters in Place

**Problem:** Reverse alphabetic characters but keep special characters at their positions.

**Java Reference:** `ReverseKeepingSpecialCharsAtItsOwnPlace.java`

```rust
fn reverse_keep_special_chars(s: &str) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    let mut left = 0;
    let mut right = chars.len() - 1;
    
    while left < right {
        // Skip non-alphanumeric from left
        if !chars[left].is_alphanumeric() {
            left += 1;
            continue;
        }
        
        // Skip non-alphanumeric from right
        if !chars[right].is_alphanumeric() {
            right -= 1;
            continue;
        }
        
        // Swap alphanumeric characters
        chars.swap(left, right);
        left += 1;
        right -= 1;
    }
    
    chars.into_iter().collect()
}

// Alphabetic only (not alphanumeric)
fn reverse_keep_special_alpha_only(s: &str) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    let mut left = 0;
    let mut right = chars.len() - 1;
    
    while left < right {
        if !chars[left].is_alphabetic() {
            left += 1;
            continue;
        }
        
        if !chars[right].is_alphabetic() {
            right -= 1;
            continue;
        }
        
        chars.swap(left, right);
        left += 1;
        right -= 1;
    }
    
    chars.into_iter().collect()
}

fn main() {
    let test_cases = vec![
        "a,b$c",
        "Ab,c,de!$",
        "a!!!b.c.d,e'f,ghi",
        "12#34@56",
    ];
    
    for test in test_cases {
        println!("Original:  '{}'", test);
        println!("Reversed:  '{}'", reverse_keep_special_chars(test));
        println!("Alpha only: '{}'\n", reverse_keep_special_alpha_only(test));
    }
}
```

**Expected Output:**
```
Original:  'a,b$c'
Reversed:  'c,b$a'
Alpha only: 'c,b$a'

Original:  'Ab,c,de!$'
Reversed:  'ed,c,bA!$'
Alpha only: 'ed,c,bA!$'
```

---

### 9.9 Print Characters by Frequency

**Problem:** Print each character in a string the number of times it appears.

**Java Reference:** `PrintAccordingToTheFrequencyOfItsOccurenceInGivenString.java`

```rust
use std::collections::HashMap;

fn print_by_frequency(s: &str) -> String {
    let mut freq: HashMap<char, usize> = HashMap::new();
    
    // Count frequencies
    for ch in s.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    
    // Build result maintaining original order
    let mut result = String::new();
    let mut seen = HashMap::new();
    
    for ch in s.chars() {
        if !seen.contains_key(&ch) {
            let count = freq[&ch];
            for _ in 0..count {
                result.push(ch);
            }
            seen.insert(ch, true);
        }
    }
    
    result
}

// Sort by frequency (descending)
fn sort_by_frequency(s: &str) -> String {
    let mut freq: HashMap<char, usize> = HashMap::new();
    
    for ch in s.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    
    let mut freq_vec: Vec<(char, usize)> = freq.into_iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(&a.1));
    
    let mut result = String::new();
    for (ch, count) in freq_vec {
        for _ in 0..count {
            result.push(ch);
        }
    }
    
    result
}

fn main() {
    let text = "programming";
    
    println!("Original: {}", text);
    println!("By frequency (order preserved): {}", print_by_frequency(text));
    println!("Sorted by frequency: {}", sort_by_frequency(text));
}
```

---

## 10. Interview Tips & Patterns

### Common Rust Patterns for Technical Interviews

#### Pattern 1: Iterator Chaining
```rust
let result: Vec<_> = data.iter()
    .filter(|x| x.is_valid())
    .map(|x| x.transform())
    .collect();
```

#### Pattern 2: Option Handling
```rust
// Using match
match value {
    Some(v) => println!("Got: {}", v),
    None => println!("Nothing"),
}

// Using if let
if let Some(v) = value {
    println!("Got: {}", v);
}

// Using map/and_then
value.map(|v| v * 2).unwrap_or(0)
```

#### Pattern 3: Result Error Handling
```rust
fn process() -> Result<i32, String> {
    let value = risky_operation()?;
    Ok(value * 2)
}
```

#### Pattern 4: HashMap Operations
```rust
// Insert or update
*map.entry(key).or_insert(0) += 1;

// Get with default
let value = map.get(&key).unwrap_or(&default);

// Entry API
map.entry(key).or_insert_with(|| expensive_computation());
```

#### Pattern 5: Slice Operations
```rust
// Split at index
let (left, right) = arr.split_at(mid);

// Windows and chunks
for window in arr.windows(3) { }
for chunk in arr.chunks(5) { }

// Partition
let (evens, odds): (Vec<_>, Vec<_>) = 
    nums.iter().partition(|&&x| x % 2 == 0);
```

### Time Complexity Quick Reference

| Operation | Vec | HashMap | BTreeMap | HashSet |
|-----------|-----|---------|----------|---------|
| Access | O(1) | O(1) | O(log n) | N/A |
| Insert | O(1)* | O(1)* | O(log n) | O(1)* |
| Delete | O(n) | O(1)* | O(log n) | O(1)* |
| Search | O(n) | O(1)* | O(log n) | O(1)* |

*Average case, worst case O(n)

### Interview Checklist

- [ ] Understand problem requirements clearly
- [ ] Ask about edge cases (empty input, duplicates, negatives)
- [ ] Discuss time/space complexity before coding
- [ ] Start with brute force, then optimize
- [ ] Write clean, readable code with good variable names
- [ ] Test with sample inputs
- [ ] Handle error cases appropriately
- [ ] Explain your thought process

### Common Edge Cases to Consider

1. **Empty inputs**: `[]`, `""`
2. **Single element**: `[1]`, `"a"`
3. **Duplicates**: `[1, 1, 1]`
4. **Negative numbers**: `[-5, -3, -1]`
5. **Mixed positive/negative**: `[1, -2, 3]`
6. **Zero**: `[0, 1, 2]`
7. **Large numbers**: Integer overflow
8. **Unicode/special characters** in strings
9. **Sorted vs unsorted** data
10. **Mutable vs immutable** requirements

---

**Happy Coding! 🦀 Master these patterns and you'll ace your Rust interviews!**
