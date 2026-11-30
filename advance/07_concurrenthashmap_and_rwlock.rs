// Java: ConcurrentHashMapFailSafe.java, ConcurrentHashMapInternalWorkingInJava.java,
//       HashMapConcurrentHashMap.java, WhyHashMapIsNotThreadSafe.java
// Rust: RwLock<HashMap<K,V>> as ConcurrentHashMap equivalent.
//       Also: DashMap-pattern manual sharded map (std only, no external crates),
//       and atomic snapshots with SeqLock concept.

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    thread,
};

// ---------- 1. RwLock<HashMap> — concurrent reads, exclusive writes ----------
//             Java equivalent: ConcurrentHashMap with read/write lock semantics
fn rwlock_map() {
    let map: Arc<RwLock<HashMap<String, i32>>> = Arc::new(RwLock::new(HashMap::new()));

    // initial data
    {
        let mut m = map.write().unwrap();
        m.insert("java".into(), 1);
        m.insert("rust".into(), 2);
        m.insert("go".into(), 3);
    }

    // 5 reader threads (concurrent)
    let readers: Vec<_> = (0..5).map(|i| {
        let m = Arc::clone(&map);
        thread::spawn(move || {
            let read = m.read().unwrap();
            println!("  Reader-{}: rust={:?}", i, read.get("rust"));
        })
    }).collect();

    // 2 writer threads (each inserts/updates a key)
    let writers: Vec<_> = (0..2).map(|i| {
        let m = Arc::clone(&map);
        let key = format!("key-{}", i);
        thread::spawn(move || {
            let mut write = m.write().unwrap();
            write.insert(key.clone(), i * 100);
            println!("  Writer-{}: inserted {} = {}", i, key, i * 100);
        })
    }).collect();

    for h in readers { h.join().unwrap(); }
    for h in writers { h.join().unwrap(); }

    println!("  Final map: {:?}", map.read().unwrap().clone());
}

// ---------- 2. Sharded Map (manual sharding = what ConcurrentHashMap does internally) ----------
//             Java: ConcurrentHashMap uses 16 segments by default
const SHARDS: usize = 16;

struct ShardedMap {
    shards: Vec<RwLock<HashMap<String, i32>>>,
}

impl ShardedMap {
    fn new() -> Self {
        ShardedMap { shards: (0..SHARDS).map(|_| RwLock::new(HashMap::new())).collect() }
    }

    fn shard(&self, key: &str) -> usize {
        let h: usize = key.bytes().fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
        h % SHARDS
    }

    fn insert(&self, key: String, val: i32) {
        let idx = self.shard(&key);
        self.shards[idx].write().unwrap().insert(key, val);
    }

    fn get(&self, key: &str) -> Option<i32> {
        let idx = self.shard(key);
        self.shards[idx].read().unwrap().get(key).copied()
    }

    fn remove(&self, key: &str) -> Option<i32> {
        let idx = self.shard(key);
        self.shards[idx].write().unwrap().remove(key)
    }

    fn total_len(&self) -> usize {
        self.shards.iter().map(|s| s.read().unwrap().len()).sum()
    }
}

fn sharded_map() {
    let map = Arc::new(ShardedMap::new());

    // concurrent inserts from multiple threads
    let handles: Vec<_> = (0..10).map(|i| {
        let m = Arc::clone(&map);
        thread::spawn(move || {
            m.insert(format!("user:{}", i), i * 10);
        })
    }).collect();
    for h in handles { h.join().unwrap(); }

    println!("  Sharded map total entries: {}", map.total_len());
    println!("  user:5 = {:?}", map.get("user:5"));
    map.remove("user:5");
    println!("  After remove, user:5 = {:?}", map.get("user:5"));
    println!("  After remove, total entries: {}", map.total_len());
}

// ---------- 3. compute / computeIfAbsent / merge equivalents ----------
fn compute_patterns() {
    let map: Arc<RwLock<HashMap<String, i32>>> = Arc::new(RwLock::new(HashMap::new()));
    let keys = ["apple", "banana", "apple", "cherry", "banana", "apple"];

    for key in &keys {
        // computeIfAbsent + increment  (Java: map.merge(key, 1, Integer::sum))
        let mut m = map.write().unwrap();
        let entry = m.entry(key.to_string()).or_insert(0);
        *entry += 1;
    }

    println!("  Frequency map: {:?}", map.read().unwrap().clone());

    // ConcurrentHashMap.putIfAbsent equivalent
    {
        let mut m = map.write().unwrap();
        m.entry("date".to_string()).or_insert(99);     // inserts only if absent
        m.entry("apple".to_string()).or_insert(99);    // no-op — already present
    }
    println!("  After putIfAbsent: {:?}", map.read().unwrap().clone());
}

fn main() {
    println!("1. RwLock<HashMap> — Java ConcurrentHashMap semantic:");
    rwlock_map();

    println!("\n2. Sharded HashMap (16 segments, like ConcurrentHashMap internals):");
    sharded_map();

    println!("\n3. compute/computeIfAbsent/merge patterns:");
    compute_patterns();
}
