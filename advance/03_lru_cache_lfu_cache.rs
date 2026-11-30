// LeetCode LC 146: LRU Cache  (Rust: HashMap + doubly-linked list via VecDeque trick)
// LeetCode LC 460: LFU Cache  (HashMap + min-heap approach, std only)
// Java: CachingProxy.java (ProxyPattern with caching)

use std::collections::{HashMap, VecDeque};

// ---------- LRU Cache (O(1) get/put) ----------
// We use HashMap<key, (value, age)> + a VecDeque as "access log".
// A clean production impl would use a doubly-linked list; this version
// uses a HashMap<key,value> + VecDeque<key> as access order.
// Keys are promoted on get/put by removing from the queue and re-inserting.

pub struct LruCache {
    cap:   usize,
    map:   HashMap<i32, i32>,
    order: VecDeque<i32>, // front = LRU, back = MRU
}

impl LruCache {
    pub fn new(capacity: usize) -> Self {
        LruCache { cap: capacity, map: HashMap::new(), order: VecDeque::new() }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        if self.map.contains_key(&key) {
            self.touch(key);
            *self.map.get(&key).unwrap()
        } else {
            -1
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.map.contains_key(&key) {
            self.touch(key);
            self.map.insert(key, value);
        } else {
            if self.map.len() == self.cap {
                if let Some(evict) = self.order.pop_front() {
                    self.map.remove(&evict);
                }
            }
            self.map.insert(key, value);
            self.order.push_back(key);
        }
    }

    fn touch(&mut self, key: i32) {
        if let Some(pos) = self.order.iter().position(|&k| k == key) {
            self.order.remove(pos);
            self.order.push_back(key);
        }
    }
}

// ---------- LFU Cache (O(log n) with min-heap) ----------
// Each entry stores value + freq. We use a BinaryHeap min-heap keyed by (-freq, -age).

use std::collections::BinaryHeap;
use std::cmp::Reverse;

struct Entry { freq: u64, age: u64, key: i32, val: i32 }

pub struct LfuCache {
    cap:    usize,
    time:   u64,
    map:    HashMap<i32, (i32, u64, u64)>, // key -> (val, freq, last_used)
    heap:   BinaryHeap<Reverse<(u64, u64, i32)>>, // (freq, age, key)
}

impl LfuCache {
    pub fn new(cap: usize) -> Self {
        LfuCache { cap, time: 0, map: HashMap::new(), heap: BinaryHeap::new() }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        if let Some(e) = self.map.get_mut(&key) {
            self.time += 1;
            e.1 += 1;
            e.2 = self.time;
            self.heap.push(Reverse((e.1, e.2, key)));
            e.0
        } else { -1 }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.cap == 0 { return; }
        self.time += 1;
        if let Some(e) = self.map.get_mut(&key) {
            e.0 = value;
            e.1 += 1;
            e.2 = self.time;
            self.heap.push(Reverse((e.1, e.2, key)));
            return;
        }
        // evict if necessary
        while self.map.len() == self.cap {
            if let Some(Reverse((freq, age, k))) = self.heap.pop() {
                if let Some(e) = self.map.get(&k) {
                    if e.1 == freq && e.2 == age {
                        self.map.remove(&k);
                        break;
                    }
                    // stale heap entry — keep evicting
                }
            }
        }
        self.map.insert(key, (value, 1, self.time));
        self.heap.push(Reverse((1, self.time, key)));
    }
}

fn main() {
    // LRU test (LC 146 example)
    println!("LRU Cache capacity=2:");
    let mut lru = LruCache::new(2);
    lru.put(1, 1);
    lru.put(2, 2);
    println!("  get(1) = {} (expect 1)", lru.get(1));
    lru.put(3, 3); // evicts key 2
    println!("  get(2) = {} (expect -1)", lru.get(2));
    lru.put(4, 4); // evicts key 1
    println!("  get(1) = {} (expect -1)", lru.get(1));
    println!("  get(3) = {} (expect 3)", lru.get(3));
    println!("  get(4) = {} (expect 4)", lru.get(4));

    // LFU test (LC 460 example)
    println!("\nLFU Cache capacity=2:");
    let mut lfu = LfuCache::new(2);
    lfu.put(1, 1);
    lfu.put(2, 2);
    println!("  get(1) = {} (expect 1)", lfu.get(1)); // freq[1]=2
    lfu.put(3, 3); // evict key 2 (freq 1)
    println!("  get(2) = {} (expect -1)", lfu.get(2));
    println!("  get(3) = {} (expect 3)", lfu.get(3));
    lfu.put(4, 4); // evict key 1 or 3 (both freq 2, 3 is more recent so evict 1)
    println!("  get(1) = {} (expect -1)", lfu.get(1));
    println!("  get(3) = {} (expect 3)", lfu.get(3));
    println!("  get(4) = {} (expect 4)", lfu.get(4));
}
