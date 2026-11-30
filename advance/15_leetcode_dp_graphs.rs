// LeetCode — Dynamic Programming + Graphs (must-know for senior Rust roles):
// LC 198: House Robber            — DP O(n)
// LC 213: House Robber II         — circular DP
// LC 70 : Climbing Stairs         — DP / Fibonacci
// LC 139: Word Break              — DP + HashSet
// LC 416: Partition Equal Subset  — 0/1 knapsack DP
// LC 207: Course Schedule         — cycle detection (DFS)
// LC 210: Course Schedule II      — topological order (Kahn's BFS)
// LC 547: Number of Provinces     — Union-Find
// LC 684: Redundant Connection    — Union-Find
// LC 743: Network Delay Time      — Dijkstra
// Java: JavaGraph.java, BFS.java, DFS.java (DeBruijn + graph programs)

use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::cmp::Reverse;

// LC 198 — House Robber
fn rob(nums: &[i32]) -> i32 {
    let (mut prev2, mut prev1) = (0, 0);
    for &n in nums {
        let cur = prev1.max(prev2 + n);
        prev2 = prev1; prev1 = cur;
    }
    prev1
}

// LC 213 — House Robber II (circular)
fn rob2(nums: &[i32]) -> i32 {
    if nums.len() == 1 { return nums[0]; }
    rob(&nums[..nums.len()-1]).max(rob(&nums[1..]))
}

// LC 70 — Climbing Stairs
fn climb_stairs(n: u32) -> u64 {
    let (mut a, mut b) = (1u64, 1u64);
    for _ in 1..n { (a, b) = (b, a + b); }
    b
}

// LC 139 — Word Break
fn word_break(s: &str, dict: &[&str]) -> bool {
    let set: HashSet<&str> = dict.iter().copied().collect();
    let n = s.len();
    let mut dp = vec![false; n + 1];
    dp[0] = true;
    for i in 1..=n {
        for j in 0..i {
            if dp[j] && set.contains(&s[j..i]) { dp[i] = true; break; }
        }
    }
    dp[n]
}

// LC 416 — Partition Equal Subset Sum (0/1 knapsack)
fn can_partition(nums: &[i32]) -> bool {
    let sum: i32 = nums.iter().sum();
    if sum % 2 != 0 { return false; }
    let target = (sum / 2) as usize;
    let mut dp = vec![false; target + 1];
    dp[0] = true;
    for &n in nums {
        for j in (n as usize..=target).rev() {
            dp[j] = dp[j] || dp[j - n as usize];
        }
    }
    dp[target]
}

// LC 207 — Course Schedule (cycle detection with DFS)
fn can_finish(n: usize, prereqs: &[[usize; 2]]) -> bool {
    let mut graph = vec![vec![]; n];
    for p in prereqs { graph[p[1]].push(p[0]); }
    let mut state = vec![0u8; n]; // 0=unvisited, 1=visiting, 2=done
    fn dfs(node: usize, graph: &Vec<Vec<usize>>, state: &mut Vec<u8>) -> bool {
        if state[node] == 1 { return false; } // cycle
        if state[node] == 2 { return true;  }
        state[node] = 1;
        for &next in &graph[node] {
            if !dfs(next, graph, state) { return false; }
        }
        state[node] = 2;
        true
    }
    (0..n).all(|i| dfs(i, &graph, &mut state))
}

// LC 210 — Course Schedule II (Kahn's BFS topological sort)
fn find_order(n: usize, prereqs: &[[usize; 2]]) -> Vec<usize> {
    let mut graph = vec![vec![]; n];
    let mut in_deg = vec![0usize; n];
    for p in prereqs { graph[p[1]].push(p[0]); in_deg[p[0]] += 1; }
    let mut q: VecDeque<usize> = (0..n).filter(|&i| in_deg[i] == 0).collect();
    let mut order = Vec::new();
    while let Some(node) = q.pop_front() {
        order.push(node);
        for &next in &graph[node] {
            in_deg[next] -= 1;
            if in_deg[next] == 0 { q.push_back(next); }
        }
    }
    if order.len() == n { order } else { vec![] }
}

// LC 547 — Number of Provinces (Union-Find)
struct UnionFind { parent: Vec<usize>, rank: Vec<usize> }
impl UnionFind {
    fn new(n: usize) -> Self { UnionFind { parent: (0..n).collect(), rank: vec![0; n] } }
    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x { self.parent[x] = self.find(self.parent[x]); }
        self.parent[x]
    }
    fn union(&mut self, x: usize, y: usize) -> bool {
        let (rx, ry) = (self.find(x), self.find(y));
        if rx == ry { return false; }
        if self.rank[rx] < self.rank[ry] { self.parent[rx] = ry; }
        else if self.rank[rx] > self.rank[ry] { self.parent[ry] = rx; }
        else { self.parent[ry] = rx; self.rank[rx] += 1; }
        true
    }
}

fn find_provinces(connected: &Vec<Vec<i32>>) -> usize {
    let n = connected.len();
    let mut uf = UnionFind::new(n);
    for i in 0..n {
        for j in i+1..n {
            if connected[i][j] == 1 { uf.union(i, j); }
        }
    }
    (0..n).filter(|&i| uf.find(i) == i).count()
}

// LC 743 — Network Delay Time (Dijkstra)
fn network_delay(times: &[[usize; 3]], n: usize, k: usize) -> i64 {
    let mut graph: HashMap<usize, Vec<(usize, i64)>> = HashMap::new();
    for t in times { graph.entry(t[0]).or_default().push((t[1], t[2] as i64)); }
    let mut dist = vec![i64::MAX; n + 1];
    dist[k] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0i64, k)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] { continue; }
        for &(v, w) in graph.get(&u).unwrap_or(&vec![]) {
            if dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                heap.push(Reverse((dist[v], v)));
            }
        }
    }
    let max = *dist[1..=n].iter().max().unwrap();
    if max == i64::MAX { -1 } else { max }
}

fn main() {
    println!("LC 198 House Robber [2,7,9,3,1]  = {}", rob(&[2,7,9,3,1]));
    println!("LC 213 House Robber II [2,3,2]   = {}", rob2(&[2,3,2]));
    println!("LC 70  Climb Stairs(10)           = {}", climb_stairs(10));
    println!("LC 139 Word Break 'leetcode' dict=[leet,code] = {}", word_break("leetcode", &["leet","code"]));
    println!("LC 139 Word Break 'catsandog' dict=[cats,dog,sand,and,cat] = {}", word_break("catsandog",&["cats","dog","sand","and","cat"]));
    println!("LC 416 Can partition [1,5,11,5]   = {}", can_partition(&[1,5,11,5]));
    println!("LC 416 Can partition [1,2,3,5]    = {}", can_partition(&[1,2,3,5]));
    println!("LC 207 Can finish 2 courses [[1,0]] = {}", can_finish(2, &[[1,0]]));
    println!("LC 207 Can finish 2 courses [[1,0],[0,1]] = {}", can_finish(2, &[[1,0],[0,1]]));
    println!("LC 210 Course order 4 [[1,0],[2,0],[3,1],[3,2]] = {:?}", find_order(4, &[[1,0],[2,0],[3,1],[3,2]]));
    let grid = vec![vec![1,1,0],vec![1,1,0],vec![0,0,1]];
    println!("LC 547 Provinces in [[1,1,0],[1,1,0],[0,0,1]] = {}", find_provinces(&grid));
    println!("LC 743 Network delay [[2,1,1],[2,3,1],[3,4,1]] n=4 k=2 = {}", network_delay(&[[2,1,1],[2,3,1],[3,4,1]], 4, 2));
}
