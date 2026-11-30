// Java: AccessArrayListIndexWise.java, ArrayListAndLinkedList.java,
//       DifferenceBetweenArrayListAndLinkedList.java, JavaCollectionList.java,
//       JavaCollectionSet.java, JavaCollectionHashTable.java,
//       CollectTheSortedStreamOfMapEntriesBackIntoALinkedHashMap.java
// Rust: Vec (ArrayList), VecDeque (LinkedList), HashSet, BTreeSet, LinkedHashMap via IndexMap
//       pattern — all std-only. Each section mirrors the Java collection equivalent.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

fn main() {
    // ── 1. Vec  ≈  ArrayList  ────────────────────────────────────────────────
    println!("1. Vec (ArrayList):");
    let mut list: Vec<String> = Vec::new();
    list.push("Java".into());
    list.push("Rust".into());
    list.push("Go".into());
    list.insert(1, "Kotlin".into());          // insert at index
    println!("   list: {:?}", list);
    println!("   index 2: {}", list[2]);       // random access O(1)
    list.retain(|s| s != "Go");               // removeIf
    println!("   after removeIf 'Go': {:?}", list);
    list.sort();
    println!("   sorted: {:?}", list);
    println!("   contains 'Rust': {}", list.contains(&"Rust".to_string()));

    // ── 2. VecDeque  ≈  LinkedList  ──────────────────────────────────────────
    println!("\n2. VecDeque (LinkedList):");
    let mut deque: VecDeque<i32> = VecDeque::new();
    deque.push_back(10);
    deque.push_back(20);
    deque.push_front(5);                      // addFirst
    deque.push_back(30);
    println!("   deque: {:?}", deque);
    println!("   peek_front: {:?}", deque.front());
    println!("   peek_back:  {:?}", deque.back());
    deque.pop_front();
    println!("   after pop_front: {:?}", deque);

    // ── 3. HashSet  ──────────────────────────────────────────────────────────
    println!("\n3. HashSet:");
    let mut hs: HashSet<i32> = HashSet::new();
    for n in [1, 2, 2, 3, 3, 3, 4] { hs.insert(n); }
    println!("   set (no dups): {:?}", {
        let mut v: Vec<_> = hs.iter().collect(); v.sort(); v });
    let a: HashSet<i32> = [1,2,3,4].into();
    let b: HashSet<i32> = [3,4,5,6].into();
    let mut inter: Vec<_> = a.intersection(&b).collect(); inter.sort();
    let mut union: Vec<_> = a.union(&b).collect(); union.sort();
    let mut diff:  Vec<_> = a.difference(&b).collect(); diff.sort();
    println!("   intersection: {:?}", inter);
    println!("   union:        {:?}", union);
    println!("   difference:   {:?}", diff);

    // ── 4. BTreeSet  ≈  TreeSet  ─────────────────────────────────────────────
    println!("\n4. BTreeSet (TreeSet — always sorted):");
    let mut ts: BTreeSet<&str> = BTreeSet::new();
    for w in ["mango","apple","banana","cherry"] { ts.insert(w); }
    println!("   BTreeSet: {:?}", ts);
    println!("   first: {:?}, last: {:?}", ts.first(), ts.last());
    println!("   range apple..cherry: {:?}", ts.range("apple".."cherry").collect::<Vec<_>>());

    // ── 5. Sorted stream of map entries → LinkedHashMap equivalent ───────────
    // Java: map.entrySet().stream().sorted(Map.Entry.comparingByValue()).collect(Collectors.toMap(..., LinkedHashMap::new))
    println!("\n5. Sorted map entries (Collectors.toMap → LinkedHashMap):");
    let scores: HashMap<&str, u32> = HashMap::from([("Alice",85),("Bob",92),("Carol",78),("Dave",92)]);
    let mut sorted_entries: Vec<(&str, u32)> = scores.into_iter().collect();
    // sort by value desc, then key asc for ties
    sorted_entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    // BTreeMap keeps insertion order via sort key — use Vec<(k,v)> as "LinkedHashMap"
    println!("   sorted by score desc: {:?}", sorted_entries);
    // rebuild into BTreeMap keyed by (desc_score, name) for ordered storage
    let ordered: BTreeMap<(std::cmp::Reverse<u32>, &str), u32> =
        sorted_entries.iter().map(|&(k, v)| ((std::cmp::Reverse(v), k), v)).collect();
    for ((_, name), score) in &ordered {
        println!("   {} -> {}", name, score);
    }

    // ── 6. Hashtable  ≈  HashMap (synchronized — Rust uses RwLock for that) ──
    println!("\n6. HashMap (Hashtable equivalent — thread-safety shown in advance/):");
    let mut ht: HashMap<u32, &str> = HashMap::new();
    ht.insert(1, "one"); ht.insert(2, "two"); ht.insert(3, "three");
    // getOrDefault
    println!("   get(2):    {}", ht.get(&2).unwrap_or(&"not found"));
    println!("   get(99):   {}", ht.get(&99).unwrap_or(&"not found"));
    // iteration
    let mut pairs: Vec<_> = ht.iter().collect(); pairs.sort_by_key(|(k,_)| *k);
    for (k, v) in pairs { println!("   {} -> {}", k, v); }
}
