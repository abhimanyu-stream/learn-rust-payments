// Java: CalculateMaxMinSumAverageUsingStream.java, FindSumOfAllElementsByReduce.java,
//       StreamFilterStartsWith.java, UseFilterFindGreaterThan30ToUpperCase.java,
//       FindLengthOfEachString.java, RemoveDuplicatesFromListOfStringUsingStreamAPI.java
// Rust: Java 8 Stream API equivalents using iterators (map / filter / reduce / collect).

#[derive(Debug)]
struct Employee {
    name: String,
    age: u32,
    salary: f64,
}

fn main() {
    let nums = vec![12, 45, 7, 89, 23, 56, 78, 4];

    // stream: sum, max, min, average, count
    let sum: i32 = nums.iter().sum();
    let max = nums.iter().max();
    let min = nums.iter().min();
    let avg = nums.iter().sum::<i32>() as f64 / nums.len() as f64;
    let count = nums.iter().filter(|&&n| n > 30).count();
    println!("Numbers: {:?}", nums);
    println!("Sum={} Max={:?} Min={:?} Avg={:.2} Count(>30)={}", sum, max, min, avg, count);

    // filter + map (toUpperCase)
    let words = vec!["rust", "java", "python", "kotlin", "ruby"];
    let upper_long: Vec<String> = words
        .iter()
        .filter(|w| w.len() >= 4)
        .map(|w| w.to_uppercase())
        .collect();
    println!("\nlen>=4 uppercased: {:?}", upper_long);

    let starts_with_p: Vec<&&str> = words.iter().filter(|w| w.starts_with('p')).collect();
    println!("Starts with 'p': {:?}", starts_with_p);

    let lengths: Vec<(String, usize)> = words
        .iter()
        .map(|w| (w.to_string(), w.chars().count()))
        .collect();
    println!("\nLength of each string: {:?}", lengths);

    // distinct (remove duplicates) — Java: stream().distinct()
    let with_dups = vec!["java", "rust", "java", "go", "rust", "java"];
    let mut distinct: Vec<&str> = with_dups.clone();
    distinct.dedup();
    distinct.sort_unstable();
    distinct.dedup();
    println!("\nDistinct of {:?} -> {:?}", with_dups, distinct);

    // reduce — Java: reduce(0, Integer::sum)
    let product: i32 = nums.iter().filter(|&&n| n % 2 == 0).product();
    println!("Product of even numbers: {}", product);

    // collect into a map: name -> salary (Java Collectors.toMap)
    let employees = vec![
        Employee { name: "Alice".into(), age: 30, salary: 90000.0 },
        Employee { name: "Bob".into(), age: 25, salary: 70000.0 },
        Employee { name: "Carol".into(), age: 35, salary: 120000.0 },
    ];
    let salary_map: std::collections::HashMap<&str, f64> =
        employees.iter().map(|e| (e.name.as_str(), e.salary)).collect();
    println!("\nEmployees: {:?}", employees);
    println!("Salary map: {:?}", salary_map);

    // maxBy / comparing salary — Java: stream().max(Comparator.comparingDouble(...))
    let top = employees.iter().max_by(|a, b| a.salary.partial_cmp(&b.salary).unwrap());
    println!("Highest paid: {:?}", top.map(|e| e.name.as_str()));
}
