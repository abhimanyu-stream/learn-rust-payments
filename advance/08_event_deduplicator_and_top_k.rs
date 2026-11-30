// Java: EventDeduplicator.java, TopKFrequentEvents.java (LC 347),
//       FromListOfStringFindMostRepeatedIPUsingStreamAPI.java,
//       HighestFrequencyWordMap.java, UserWithMaxTotalTransactionAmountPerDay.java
// Rust: event deduplication with time window, Top-K frequent elements, transaction aggregation.

use std::collections::{BinaryHeap, HashMap};
use std::cmp::Reverse;
use std::time::{Duration, Instant};

// ---------- 1. Event Deduplicator (time-window based) ----------
//             Same as Java EventDeduplicator with a ConcurrentHashMap + TTL
struct EventDeduplicator {
    seen:   HashMap<String, Instant>,
    window: Duration,
}

impl EventDeduplicator {
    fn new(window: Duration) -> Self {
        EventDeduplicator { seen: HashMap::new(), window }
    }

    fn process(&mut self, event_id: &str) -> bool {
        let now = Instant::now();
        // evict expired entries
        self.seen.retain(|_, ts| now.duration_since(*ts) < self.window);

        if self.seen.contains_key(event_id) {
            println!("  [DUPLICATE] skipped: {}", event_id);
            false
        } else {
            self.seen.insert(event_id.to_string(), now);
            println!("  [NEW] processed: {}", event_id);
            true
        }
    }
}

// ---------- 2. Top-K Frequent Elements (LC 347) — min-heap ----------
fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    let mut freq: HashMap<i32, usize> = HashMap::new();
    for &n in nums { *freq.entry(n).or_insert(0) += 1; }
    // min-heap of size k
    let mut heap: BinaryHeap<Reverse<(usize, i32)>> = BinaryHeap::new();
    for (&num, &cnt) in &freq {
        heap.push(Reverse((cnt, num)));
        if heap.len() > k { heap.pop(); }
    }
    heap.into_iter().map(|Reverse((_, n))| n).collect()
}

// ---------- 3. Top-K Frequent Words (LC 692) ----------
fn top_k_frequent_words(words: &[&str], k: usize) -> Vec<String> {
    let mut freq: HashMap<&str, i32> = HashMap::new();
    for &w in words { *freq.entry(w).or_insert(0) += 1; }
    let mut v: Vec<(&str, i32)> = freq.into_iter().collect();
    // sort by freq desc, then alpha asc
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v.into_iter().take(k).map(|(w, _)| w.to_string()).collect()
}

// ---------- 4. Most Repeated IP address ----------
fn most_repeated_ip<'a>(ips: &'a [&'a str]) -> Option<(&'a str, usize)> {
    let mut freq: HashMap<&str, usize> = HashMap::new();
    for &ip in ips { *freq.entry(ip).or_insert(0) += 1; }
    freq.into_iter().max_by_key(|(_, c)| *c)
}

// ---------- 5. User with max transaction sum per day ----------
#[derive(Debug)]
struct Transaction { user: &'static str, day: &'static str, amount: u64 }

fn top_user_per_day(txns: &[Transaction]) -> HashMap<&str, (&str, u64)> {
    let mut by_day: HashMap<&str, HashMap<&str, u64>> = HashMap::new();
    for t in txns {
        *by_day.entry(t.day).or_default().entry(t.user).or_insert(0) += t.amount;
    }
    by_day.into_iter().map(|(day, users)| {
        let (top_user, total) = users.into_iter().max_by_key(|(_, v)| *v).unwrap();
        (day, (top_user, total))
    }).collect()
}

fn main() {
    // Event deduplicator
    println!("1. Event Deduplicator (window=100ms):");
    let mut dedup = EventDeduplicator::new(Duration::from_millis(100));
    dedup.process("evt-001");
    dedup.process("evt-002");
    dedup.process("evt-001"); // duplicate
    dedup.process("evt-003");

    // Top-K Frequent Elements (LC 347)
    println!("\n2. Top-K Frequent Elements:");
    let nums = vec![1, 1, 1, 2, 2, 3];
    println!("  top_k_frequent({:?}, 2) = {:?}", nums, {
        let mut r = top_k_frequent(&nums, 2);
        r.sort();
        r
    });
    let nums2 = vec![4,1,2,2,3,3,3,4,4,4];
    println!("  top_k_frequent({:?}, 2) = {:?}", nums2, {
        let mut r = top_k_frequent(&nums2, 2);
        r.sort();
        r
    });

    // Top-K Frequent Words (LC 692)
    println!("\n3. Top-K Frequent Words:");
    let words = vec!["the","day","is","sunny","the","the","sunny","is","is"];
    println!("  top_k_words({:?}, 4) = {:?}", words, top_k_frequent_words(&words, 4));

    // Most repeated IP
    println!("\n4. Most Repeated IP:");
    let ips = vec!["10.0.0.1","10.0.0.2","10.0.0.1","10.0.0.3","10.0.0.1","10.0.0.2"];
    println!("  most_repeated_ip = {:?}", most_repeated_ip(&ips));

    // Top user per day
    println!("\n5. User with Max Transaction per Day:");
    let txns = vec![
        Transaction { user: "Alice", day: "2024-01-01", amount: 500 },
        Transaction { user: "Bob",   day: "2024-01-01", amount: 700 },
        Transaction { user: "Alice", day: "2024-01-01", amount: 300 },
        Transaction { user: "Alice", day: "2024-01-02", amount: 1000 },
        Transaction { user: "Bob",   day: "2024-01-02", amount: 400 },
    ];
    let result = top_user_per_day(&txns);
    let mut days: Vec<_> = result.iter().collect();
    days.sort_by_key(|(d, _)| *d);
    for (day, (user, total)) in days {
        println!("  {}: {} (total={})", day, user, total);
    }
}
