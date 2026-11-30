// Java: MapVariousMethods.java, MapVarious4Methods.java, GroupObjectsPatternMapKeyListValue.java,
//       CountPatternOneMap.java, TotalPatternOneMap.java, FirstOccurrenceTopWordMap.java,
//       IfTwoOrMoreWordShareTheSameHighestFrequencyMap.java, AveragePatternSumMapCountMapAvgMap.java,
//       HighestFrequencyWordMap.java, HighestFrequencyWordsMap.java,
//       CollectTheSortedStreamOfMapEntriesBackIntoALinkedHashMap.java,
//       Top5RestaurantsBySell.java, FindRecentlyJoinedEmployee.java
// Rust: a comprehensive set of HashMap/BTreeMap interview query patterns.

use std::collections::{BTreeMap, HashMap};

// ── 1. Count pattern (frequency map) ─────────────────────────────────────────
fn count_pattern(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for &w in words { *map.entry(w.to_string()).or_insert(0) += 1; }
    map
}

// ── 2. Total (sum) pattern ────────────────────────────────────────────────────
fn total_pattern(pairs: &[(&str, i64)]) -> HashMap<String, i64> {
    let mut map = HashMap::new();
    for &(k, v) in pairs { *map.entry(k.to_string()).or_insert(0) += v; }
    map
}

// ── 3. Average pattern (sum + count → avg) ───────────────────────────────────
fn average_pattern(pairs: &[(&str, f64)]) -> HashMap<String, f64> {
    let mut sum_map: HashMap<String, (f64, usize)> = HashMap::new();
    for &(k, v) in pairs {
        let e = sum_map.entry(k.to_string()).or_insert((0.0, 0));
        e.0 += v; e.1 += 1;
    }
    sum_map.into_iter().map(|(k, (s, c))| (k, s / c as f64)).collect()
}

// ── 4. Group objects (Map<K, List<V>>) ───────────────────────────────────────
fn group_by<K: std::hash::Hash + Eq + Clone, V: Clone, F>(items: &[V], key_fn: F) -> HashMap<K, Vec<V>>
where F: Fn(&V) -> K
{
    let mut map: HashMap<K, Vec<V>> = HashMap::new();
    for item in items { map.entry(key_fn(item)).or_default().push(item.clone()); }
    map
}

// ── 5. Highest frequency word(s) ─────────────────────────────────────────────
fn highest_frequency_word(words: &[&str]) -> Vec<String> {
    let freq = count_pattern(words);
    let max = *freq.values().max().unwrap_or(&0);
    let mut winners: Vec<String> = freq.into_iter()
        .filter(|(_, c)| *c == max).map(|(w, _)| w).collect();
    winners.sort();
    winners
}

// ── 6. First occurrence (top word by position) ───────────────────────────────
fn first_occurrence_top_word<'a>(words: &'a [&'a str]) -> Option<&'a str> {
    let freq = count_pattern(words);
    let max = *freq.values().max()?;
    words.iter().find(|&&w| freq[w] == max).copied()
}

// ── 7. Top-5 restaurants by sales ─────────────────────────────────────────────
fn top_n_by_value(map: &HashMap<String, u64>, n: usize) -> Vec<(&str, u64)> {
    let mut v: Vec<(&str, u64)> = map.iter().map(|(k, &v)| (k.as_str(), v)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.into_iter().take(n).collect()
}

// ── 8. Recently joined employees (sort by join date) ─────────────────────────
#[derive(Debug, Clone)]
struct Employee { name: String, dept: String, join_date: &'static str, salary: u64 }

fn recently_joined(emps: &[Employee], n: usize) -> Vec<&Employee> {
    let mut sorted: Vec<&Employee> = emps.iter().collect();
    sorted.sort_by(|a, b| b.join_date.cmp(a.join_date));  // descending date
    sorted.into_iter().take(n).collect()
}

// ── 9. ConvertStatusEmployee (partition / reclassify) ────────────────────────
fn convert_status(emps: &[Employee]) -> HashMap<&str, Vec<&str>> {
    let mut map: HashMap<&str, Vec<&str>> = HashMap::new();
    for e in emps {
        let cat = if e.salary >= 100000 { "senior" } else if e.salary >= 60000 { "mid" } else { "junior" };
        map.entry(cat).or_default().push(e.name.as_str());
    }
    map
}

// ── 10. SortFlowerAndPrintAverageSpanOfLifeUsingStreamAPI ─────────────────────
#[derive(Debug, Clone)]
struct Flower { name: &'static str, lifespan_days: u32 }

fn avg_lifespan_sorted(flowers: &[Flower]) -> Vec<(&str, u32)> {
    let mut sorted = flowers.to_vec();
    sorted.sort_by_key(|f| f.name);
    sorted.iter().map(|f| (f.name, f.lifespan_days)).collect()
}

fn main() {
    let words = vec!["apple","banana","apple","cherry","banana","apple","date","cherry"];

    println!("1. Count pattern:");
    let freq = count_pattern(&words);
    let mut fv: Vec<_> = freq.iter().collect(); fv.sort_by_key(|(k,_)| k.clone());
    for (w, c) in &fv { println!("   {} -> {}", w, c); }

    println!("\n2. Total (sum) pattern:");
    let sales = [("Nike",500u64 as i64),("Adidas",300),("Nike",200),("Puma",400),("Adidas",150)];
    let totals = total_pattern(&sales);
    let mut tv: Vec<_> = totals.iter().collect(); tv.sort_by_key(|(k,_)| k.clone());
    for (k, v) in &tv { println!("   {} -> {}", k, v); }

    println!("\n3. Average pattern:");
    let marks = [("Alice",85.0),("Bob",90.0),("Alice",75.0),("Bob",80.0),("Carol",95.0)];
    let avgs = average_pattern(&marks);
    let mut av: Vec<_> = avgs.iter().collect(); av.sort_by_key(|(k,_)| k.clone());
    for (k, v) in &av { println!("   {} -> {:.1}", k, v); }

    println!("\n4. Group by department:");
    let emps = vec![
        Employee { name: "Alice".into(),  dept: "Eng".into(),  join_date: "2023-05-01", salary: 120000 },
        Employee { name: "Bob".into(),    dept: "Sales".into(), join_date: "2024-01-15", salary: 80000  },
        Employee { name: "Carol".into(),  dept: "Eng".into(),  join_date: "2022-11-20", salary: 95000  },
        Employee { name: "Dave".into(),   dept: "HR".into(),   join_date: "2024-03-10", salary: 55000  },
        Employee { name: "Eve".into(),    dept: "Sales".into(), join_date: "2021-07-05", salary: 70000  },
    ];
    let by_dept = group_by(&emps, |e| e.dept.clone());
    for (dept, list) in &by_dept {
        println!("   {}: {:?}", dept, list.iter().map(|e| e.name.as_str()).collect::<Vec<_>>());
    }

    println!("\n5. Highest frequency word(s):");
    println!("   {:?}", highest_frequency_word(&words));

    println!("\n6. First occurrence of top word: {:?}", first_occurrence_top_word(&words));

    println!("\n7. Top-5 restaurants:");
    let restaurants = HashMap::from([
        ("Spice Garden".to_string(), 9500u64), ("Pasta House".to_string(), 8200),
        ("Burger Barn".to_string(), 11000), ("Sushi World".to_string(), 7600),
        ("Taco Town".to_string(), 9900), ("Pizza Palace".to_string(), 8800),
    ]);
    for (r, s) in top_n_by_value(&restaurants, 5) { println!("   {:20} {}", r, s); }

    println!("\n8. Recently joined employees (top 3):");
    for e in recently_joined(&emps, 3) { println!("   {} ({})", e.name, e.join_date); }

    println!("\n9. Employee status (salary band):");
    let status = convert_status(&emps);
    let mut sk: Vec<_> = status.iter().collect(); sk.sort_by_key(|(k,_)| *k);
    for (cat, names) in sk { println!("   {:8} -> {:?}", cat, names); }

    println!("\n10. Flowers sorted by name with avg lifespan:");
    let flowers = vec![
        Flower { name: "Rose",     lifespan_days: 7  },
        Flower { name: "Lily",     lifespan_days: 5  },
        Flower { name: "Orchid",   lifespan_days: 21 },
        Flower { name: "Daisy",    lifespan_days: 3  },
        Flower { name: "Sunflower",lifespan_days: 10 },
    ];
    let avg: f64 = flowers.iter().map(|f| f.lifespan_days as f64).sum::<f64>() / flowers.len() as f64;
    for (n, d) in avg_lifespan_sorted(&flowers) { println!("   {:12} {}d", n, d); }
    println!("   avg lifespan: {:.1}d", avg);
}
