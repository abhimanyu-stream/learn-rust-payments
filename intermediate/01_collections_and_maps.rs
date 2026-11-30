// Java: HashMapBasics.java, ConvertListToMap.java, ConvertHashMapIntoArrayList.java,
//       ConvertStringIntoMap.java, SortMapObjectByValue.java, SortMapByValueDesc.java,
//       SortMapVariousWay.java, TreeMapWithComparator.java (BTreeMap = sorted map in Rust),
//       HashSetLearning.java, TreeSetBasic.java
// Rust: HashMap / BTreeMap / HashSet / BTreeSet — the Java Collections counterparts.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn main() {
    // ---------- HashMap basics ----------
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert("Rust".into(), 100);
    scores.insert("Java".into(), 95);
    *scores.entry("Rust".into()).or_insert(0) += 5; // merge()
    println!("HashMap scores: {:?}", scores);
    println!("Get 'Java' -> {:?}", scores.get("Java"));

    // ---------- String into map: "a=1,b=2,c=3" ----------
    let input = "a=1,b=2,c=3";
    let map: BTreeMap<&str, &str> = input.split(',').map(|kv| {
        let mut it = kv.split('=');
        (it.next().unwrap(), it.next().unwrap())
    }).collect();
    println!("\nString into map: {:?}", map);

    // ---------- Map into list of entries ----------
    let entries: Vec<(&String, &i32)> = scores.iter().collect();
    println!("Map into list: {:?}", entries);

    // ---------- Sorting a map by value (desc) ----------
    let word_count: HashMap<&str, i32> = HashMap::from([("apple", 3), ("banana", 7), ("cherry", 2), ("date", 7)]);
    let mut by_value: Vec<_> = word_count.iter().collect();
    by_value.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0))); // value desc, key asc for ties
    println!("\nMap sorted by value desc: {:?}", by_value);

    // ascending
    by_value.sort_by(|a, b| a.1.cmp(b.1));
    println!("Map sorted by value asc:  {:?}", by_value);

    // ---------- BTreeMap = TreeMap (always sorted by key) ----------
    let tree: BTreeMap<&str, i32> = HashMap::from([("zebra", 1), ("apple", 2), ("mango", 3)])
        .into_iter().collect();
    println!("\nBTreeMap (sorted by key, like TreeMap): {:?}", tree);
    println!("Range 'a'..'m': {:?}", tree.range("apple".."mango").collect::<Vec<_>>());

    // ---------- HashSet ----------
    let mut set: HashSet<i32> = HashSet::from([1, 2, 3, 2, 1]);
    set.insert(10);
    println!("\nHashSet: {:?}", set);
    println!("Contains 3? {}", set.contains(&3));

    // ---------- BTreeSet = TreeSet ----------
    let tree_set: BTreeSet<&str> = ["mango", "apple", "zebra", "banana"].into();
    println!("BTreeSet (sorted, like TreeSet): {:?}", tree_set);
    println!("First: {:?}, Last: {:?}", tree_set.first(), tree_set.last());
}
