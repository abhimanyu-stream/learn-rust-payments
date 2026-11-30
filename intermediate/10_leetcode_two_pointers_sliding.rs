// LeetCode — Two Pointers / Sliding Window (backend interview staples):
// LC 11 : Container With Most Water        — two pointers
// LC 167: Two Sum II – Sorted Array        — two pointers
// LC 26 : Remove Duplicates from Sorted    — two pointers
// LC 27 : Remove Element                  — two pointers
// LC 209: Min Size Subarray Sum            — sliding window
// LC 438: Find All Anagrams               — sliding window + freq array
// LC 567: Permutation in String            — sliding window + freq array
// LC 88 : Merge Sorted Array               — three-pointer in-place
// LC 905: Sort Array by Parity             — two pointers
// PairWithGivenSumInASortedArray.java, MoveZeros.java (covered earlier)

// LC 11 — Container With Most Water
fn max_water(height: &[i32]) -> i32 {
    let (mut lo, mut hi, mut best) = (0, height.len() - 1, 0);
    while lo < hi {
        best = best.max(height[lo].min(height[hi]) * (hi - lo) as i32);
        if height[lo] < height[hi] { lo += 1; } else { hi -= 1; }
    }
    best
}

// LC 167 — Two Sum II (sorted, 1-indexed)
fn two_sum_sorted(nums: &[i32], target: i32) -> (usize, usize) {
    let (mut lo, mut hi) = (0, nums.len() - 1);
    loop {
        match (nums[lo] + nums[hi]).cmp(&target) {
            std::cmp::Ordering::Equal   => return (lo + 1, hi + 1),
            std::cmp::Ordering::Less    => lo += 1,
            std::cmp::Ordering::Greater => hi -= 1,
        }
    }
}

// LC 26 — Remove Duplicates from Sorted Array (in-place)
fn remove_duplicates(nums: &mut Vec<i32>) -> usize {
    if nums.is_empty() { return 0; }
    let mut k = 1;
    for i in 1..nums.len() {
        if nums[i] != nums[k - 1] {
            nums[k] = nums[i];
            k += 1;
        }
    }
    k
}

// LC 27 — Remove Element
fn remove_element(nums: &mut Vec<i32>, val: i32) -> usize {
    let mut k = 0;
    for i in 0..nums.len() {
        if nums[i] != val { nums[k] = nums[i]; k += 1; }
    }
    k
}

// LC 209 — Minimum Size Subarray Sum
fn min_subarray_sum(target: i32, nums: &[i32]) -> usize {
    let (mut lo, mut sum, mut best) = (0, 0, usize::MAX);
    for hi in 0..nums.len() {
        sum += nums[hi];
        while sum >= target {
            best = best.min(hi - lo + 1);
            sum -= nums[lo];
            lo += 1;
        }
    }
    if best == usize::MAX { 0 } else { best }
}

// LC 438 — Find All Anagram Positions
fn find_anagrams(s: &str, p: &str) -> Vec<usize> {
    let (s, p): (Vec<u8>, Vec<u8>) = (s.bytes().collect(), p.bytes().collect());
    if p.len() > s.len() { return vec![]; }
    let mut need = [0i32; 26];
    let mut win  = [0i32; 26];
    for &c in &p  { need[(c - b'a') as usize] += 1; }
    for &c in &s[..p.len()] { win[(c - b'a') as usize] += 1; }
    let mut res = if win == need { vec![0] } else { vec![] };
    for i in p.len()..s.len() {
        win[(s[i] - b'a') as usize] += 1;
        win[(s[i - p.len()] - b'a') as usize] -= 1;
        if win == need { res.push(i + 1 - p.len()); }
    }
    res
}

// LC 567 — Permutation in String
fn check_inclusion(s1: &str, s2: &str) -> bool {
    if s1.len() > s2.len() { return false; }
    let (s1, s2): (Vec<u8>, Vec<u8>) = (s1.bytes().collect(), s2.bytes().collect());
    let mut need = [0i32; 26];
    let mut win  = [0i32; 26];
    for &c in &s1 { need[(c - b'a') as usize] += 1; }
    for &c in &s2[..s1.len()] { win[(c - b'a') as usize] += 1; }
    if win == need { return true; }
    for i in s1.len()..s2.len() {
        win[(s2[i] - b'a') as usize] += 1;
        win[(s2[i - s1.len()] - b'a') as usize] -= 1;
        if win == need { return true; }
    }
    false
}

// LC 88 — Merge Sorted Array (in-place, three pointers from end)
fn merge_sorted_array(nums1: &mut Vec<i32>, m: usize, nums2: &[i32], n: usize) {
    let (mut i, mut j, mut k) = (m as i64 - 1, n as i64 - 1, (m + n) as i64 - 1);
    while j >= 0 {
        if i >= 0 && nums1[i as usize] > nums2[j as usize] {
            nums1[k as usize] = nums1[i as usize]; i -= 1;
        } else {
            nums1[k as usize] = nums2[j as usize]; j -= 1;
        }
        k -= 1;
    }
}

// LC 905 — Sort Array By Parity (even first)
fn sort_by_parity(nums: &mut Vec<i32>) {
    let (mut lo, mut hi) = (0, nums.len() - 1);
    while lo < hi {
        if nums[lo] % 2 == 0 { lo += 1; }
        else if nums[hi] % 2 == 1 { hi -= 1; }
        else { nums.swap(lo, hi); lo += 1; hi -= 1; }
    }
}

fn main() {
    println!("LC 11  max water [1,8,6,2,5,4,8,3,7]   = {}", max_water(&[1,8,6,2,5,4,8,3,7]));
    println!("LC 167 two sum sorted [2,7,11,15] t=9   = {:?}", two_sum_sorted(&[2,7,11,15], 9));

    let mut nums = vec![1,1,2,2,3,4,4];
    let k = remove_duplicates(&mut nums);
    println!("LC 26  remove duplicates -> k={}, {:?}", k, &nums[..k]);

    let mut nums2 = vec![3,2,2,3,4];
    let k2 = remove_element(&mut nums2, 3);
    println!("LC 27  remove 3 -> k={}, {:?}", k2, &nums2[..k2]);

    println!("LC 209 min subarray sum≥7 [2,3,1,2,4,3] = {}", min_subarray_sum(7, &[2,3,1,2,4,3]));

    println!("LC 438 find anagrams \"cbaebabacd\" p=\"abc\" = {:?}", find_anagrams("cbaebabacd", "abc"));
    println!("LC 567 permutation in s \"eidbaooo\" s1=\"ab\" = {}", check_inclusion("ab", "eidbaooo"));
    println!("LC 567 permutation in s \"eidboaoo\" s1=\"ab\" = {}", check_inclusion("ab", "eidboaoo"));

    let mut m1 = vec![1,2,3,0,0,0];
    merge_sorted_array(&mut m1, 3, &[2,5,6], 3);
    println!("LC 88  merge sorted arrays = {:?}", m1);

    let mut parity = vec![3,1,2,4,6,5];
    sort_by_parity(&mut parity);
    println!("LC 905 sort by parity {:?} -> {:?}", vec![3,1,2,4,6,5], parity);
}
