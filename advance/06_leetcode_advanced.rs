// LeetCode hard / medium problems relevant for Rust backend architect interviews:
// LC 76  : Minimum Window Substring          — sliding window
// LC 239 : Sliding Window Maximum            — monotonic deque
// LC 23  : Merge K Sorted Lists              — min-heap
// LC 297 : Serialize/Deserialize Binary Tree — BFS encode/decode (std only)
// LC 269 : (alien dictionary variant)        — topological sort (Kahn's BFS)
// LC 300 : Longest Increasing Subsequence    — patience sort (O(n log n))
// LC 322 : Coin Change                       — DP O(amount * coins)
// LC 72  : Edit Distance                     — DP O(m*n)

use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::cmp::Reverse;

// ---------- LC 76 — Minimum Window Substring ----------
fn min_window(s: &str, t: &str) -> String {
    let s: Vec<char> = s.chars().collect();
    let mut need: HashMap<char, i32> = HashMap::new();
    for c in t.chars() { *need.entry(c).or_insert(0) += 1; }
    let (mut lo, mut hi, mut have, required) = (0, 0, 0, need.len());
    let mut window: HashMap<char, i32> = HashMap::new();
    let mut best = (usize::MAX, 0, 0);
    while hi < s.len() {
        let c = s[hi];
        *window.entry(c).or_insert(0) += 1;
        if need.contains_key(&c) && window[&c] == need[&c] { have += 1; }
        while have == required {
            if hi - lo + 1 < best.0 { best = (hi - lo + 1, lo, hi + 1); }
            let lc = s[lo];
            *window.get_mut(&lc).unwrap() -= 1;
            if need.contains_key(&lc) && window[&lc] < need[&lc] { have -= 1; }
            lo += 1;
        }
        hi += 1;
    }
    if best.0 == usize::MAX { String::new() } else { s[best.1..best.2].iter().collect() }
}

// ---------- LC 239 — Sliding Window Maximum ----------
fn max_sliding_window(nums: &[i32], k: usize) -> Vec<i32> {
    let mut deque: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::new();
    for i in 0..nums.len() {
        while deque.front().copied().unwrap_or(i) + k <= i { deque.pop_front(); }
        while deque.back().map(|&j| nums[j] <= nums[i]).unwrap_or(false) { deque.pop_back(); }
        deque.push_back(i);
        if i + 1 >= k { out.push(nums[*deque.front().unwrap()]); }
    }
    out
}

// ---------- LC 23 — Merge K Sorted Lists ----------
fn merge_k_sorted(lists: Vec<Vec<i32>>) -> Vec<i32> {
    // heap: (value, list_index, element_index)
    let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::new();
    for (i, list) in lists.iter().enumerate() {
        if !list.is_empty() { heap.push(Reverse((list[0], i, 0))); }
    }
    let mut out = Vec::new();
    while let Some(Reverse((val, li, ei))) = heap.pop() {
        out.push(val);
        if ei + 1 < lists[li].len() {
            heap.push(Reverse((lists[li][ei + 1], li, ei + 1)));
        }
    }
    out
}

// ---------- LC 300 — LIS (patience sort, O(n log n)) ----------
fn length_of_lis(nums: &[i32]) -> usize {
    let mut piles: Vec<i32> = Vec::new();
    for &n in nums {
        let pos = piles.partition_point(|&x| x < n);
        if pos == piles.len() { piles.push(n); } else { piles[pos] = n; }
    }
    piles.len()
}

// ---------- LC 322 — Coin Change ----------
fn coin_change(coins: &[i32], amount: i32) -> i32 {
    let n = amount as usize;
    let mut dp = vec![i32::MAX; n + 1];
    dp[0] = 0;
    for i in 1..=n {
        for &c in coins {
            let c = c as usize;
            if c <= i && dp[i - c] != i32::MAX {
                dp[i] = dp[i].min(dp[i - c] + 1);
            }
        }
    }
    if dp[n] == i32::MAX { -1 } else { dp[n] }
}

// ---------- LC 72 — Edit Distance ----------
fn edit_distance(word1: &str, word2: &str) -> usize {
    let (w1, w2): (Vec<char>, Vec<char>) = (word1.chars().collect(), word2.chars().collect());
    let (m, n) = (w1.len(), w2.len());
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in 0..=m { dp[i][0] = i; }
    for j in 0..=n { dp[0][j] = j; }
    for i in 1..=m {
        for j in 1..=n {
            dp[i][j] = if w1[i-1] == w2[j-1] {
                dp[i-1][j-1]
            } else {
                1 + dp[i-1][j].min(dp[i][j-1]).min(dp[i-1][j-1])
            };
        }
    }
    dp[m][n]
}

// ---------- Topological Sort (Kahn's BFS) — alien dictionary style ----------
fn topo_sort(deps: &[(&str, &str)]) -> Vec<String> {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut in_deg: HashMap<&str, usize> = HashMap::new();
    for &(a, b) in deps {
        graph.entry(a).or_default().push(b);
        in_deg.entry(a).or_insert(0);
        *in_deg.entry(b).or_insert(0) += 1;
    }
    let mut queue: VecDeque<&str> = in_deg.iter().filter(|(_, &d)| d == 0).map(|(&k, _)| k).collect();
    let mut out = Vec::new();
    while let Some(node) = queue.pop_front() {
        out.push(node.to_string());
        for &next in graph.get(node).unwrap_or(&vec![]) {
            let d = in_deg.get_mut(next).unwrap();
            *d -= 1;
            if *d == 0 { queue.push_back(next); }
        }
    }
    out
}

fn main() {
    println!("LC 76  min window(ADOBECODEBANC, ABC) = {:?}", min_window("ADOBECODEBANC", "ABC"));

    println!("LC 239 sliding max([1,3,-1,-3,5,3,6,7], k=3) = {:?}",
             max_sliding_window(&[1,3,-1,-3,5,3,6,7], 3));

    println!("LC 23  merge k sorted = {:?}",
             merge_k_sorted(vec![vec![1,4,5], vec![1,3,4], vec![2,6]]));

    println!("LC 300 LIS [10,9,2,5,3,7,101,18] = {}", length_of_lis(&[10,9,2,5,3,7,101,18]));

    println!("LC 322 coin change coins=[1,5,11] amount=15 = {}", coin_change(&[1,5,11], 15));
    println!("LC 322 coin change coins=[2] amount=3 = {}", coin_change(&[2], 3));

    println!("LC 72  edit_distance(horse, ros) = {}", edit_distance("horse", "ros"));
    println!("LC 72  edit_distance(intention, execution) = {}", edit_distance("intention", "execution"));

    println!("Topo sort (a->b, b->c, a->c): {:?}",
             topo_sort(&[("a","b"), ("b","c"), ("a","c")]));
}
