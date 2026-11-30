// LeetCode programs relevant to Rust backend developer/architect:
// LC 1 : Two Sum               — HashMap O(n)
// LC 15: 3Sum                  — Sort + two pointers
// LC 42: Trapping Rain Water   — Two pointers
// LC 53: Maximum Subarray      — Kadane
// LC 152: Max Product Subarray
// LC 283: Move Zeros
// LC 121: Best Time to Buy/Sell (StockPriceFindMaxProfit.java)
// LC 56: Merge Intervals
// LC 128: Longest Consecutive Sequence — HashSet O(n)

use std::collections::{HashMap, HashSet};

// LC 1 — Two Sum
fn two_sum(nums: &[i32], target: i32) -> (usize, usize) {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (i, &n) in nums.iter().enumerate() {
        let need = target - n;
        if let Some(&j) = seen.get(&need) {
            return (j, i);
        }
        seen.insert(n, i);
    }
    panic!("No solution")
}

// LC 15 — 3Sum
fn three_sum(nums: &[i32]) -> Vec<[i32; 3]> {
    let mut a = nums.to_vec();
    a.sort_unstable();
    let mut res = Vec::new();
    for i in 0..a.len() {
        if i > 0 && a[i] == a[i - 1] { continue; }
        let (mut lo, mut hi) = (i + 1, a.len() - 1);
        while lo < hi {
            let s = a[i] + a[lo] + a[hi];
            if s == 0 {
                res.push([a[i], a[lo], a[hi]]);
                while lo < hi && a[lo] == a[lo + 1] { lo += 1; }
                while lo < hi && a[hi] == a[hi - 1] { hi -= 1; }
                lo += 1; hi -= 1;
            } else if s < 0 { lo += 1; } else { hi -= 1; }
        }
    }
    res
}

// LC 42 — Trapping Rain Water
fn trap_water(heights: &[i32]) -> i32 {
    let (mut lo, mut hi) = (0, heights.len() - 1);
    let (mut left_max, mut right_max) = (0, 0);
    let mut water = 0;
    while lo < hi {
        if heights[lo] < heights[hi] {
            if heights[lo] >= left_max { left_max = heights[lo]; }
            else { water += left_max - heights[lo]; }
            lo += 1;
        } else {
            if heights[hi] >= right_max { right_max = heights[hi]; }
            else { water += right_max - heights[hi]; }
            hi -= 1;
        }
    }
    water
}

// LC 53 — Maximum Subarray (Kadane)
fn max_subarray(nums: &[i32]) -> i32 {
    let (mut max_sum, mut cur) = (nums[0], nums[0]);
    for &n in &nums[1..] {
        cur = cur.max(0) + n;
        max_sum = max_sum.max(cur);
    }
    max_sum
}

// LC 152 — Max Product Subarray
fn max_product(nums: &[i32]) -> i32 {
    let (mut max_p, mut min_p, mut result) = (nums[0], nums[0], nums[0]);
    for &n in &nums[1..] {
        let candidates = [n, max_p * n, min_p * n];
        max_p = *candidates.iter().max().unwrap();
        min_p = *candidates.iter().min().unwrap();
        result = result.max(max_p);
    }
    result
}

// LC 121 — Best time to buy/sell stock
fn max_profit(prices: &[i32]) -> i32 {
    let (mut min_price, mut profit) = (i32::MAX, 0);
    for &p in prices {
        min_price = min_price.min(p);
        profit = profit.max(p - min_price);
    }
    profit
}

// LC 56 — Merge Intervals
fn merge_intervals(intervals: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut v = intervals.to_vec();
    v.sort_by_key(|a| a[0]);
    let mut merged: Vec<[i32; 2]> = Vec::new();
    for iv in v {
        match merged.last_mut() {
            Some(last) if iv[0] <= last[1] => last[1] = last[1].max(iv[1]),
            _ => merged.push(iv),
        }
    }
    merged
}

// LC 128 — Longest Consecutive Sequence O(n)
fn longest_consecutive(nums: &[i32]) -> usize {
    let set: HashSet<i32> = nums.iter().copied().collect();
    let mut best = 0;
    for &n in &set {
        if !set.contains(&(n - 1)) {
            let mut cur = n;
            let mut len = 1;
            while set.contains(&(cur + 1)) { cur += 1; len += 1; }
            best = best.max(len);
        }
    }
    best
}

fn main() {
    println!("LC 1 - Two Sum [2,7,11,15] target=9: {:?}", two_sum(&[2, 7, 11, 15], 9));

    println!("LC 15 - 3Sum [-1,0,1,2,-1,-4]: {:?}", three_sum(&[-1, 0, 1, 2, -1, -4]));

    println!("LC 42 - Trap water [0,1,0,2,1,0,1,3,2,1,2,1]: {}",
             trap_water(&[0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]));

    println!("LC 53 - Max subarray [-2,1,-3,4,-1,2,1,-5,4]: {}",
             max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]));

    println!("LC 152 - Max product [2,3,-2,4]: {}",
             max_product(&[2, 3, -2, 4]));

    println!("LC 121 - Best profit [7,1,5,3,6,4]: {}",
             max_profit(&[7, 1, 5, 3, 6, 4]));

    println!("LC 56 - Merge intervals [[1,3],[2,6],[8,10],[15,18]]: {:?}",
             merge_intervals(&[[1, 3], [2, 6], [8, 10], [15, 18]]));

    println!("LC 128 - Longest consecutive [100,4,200,1,3,2]: {}",
             longest_consecutive(&[100, 4, 200, 1, 3, 2]));
}
