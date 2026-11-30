// Java: FindNthHighestSalary.java, FindSecondHighestSalaryStreamApi.java, GroupByStreamAPI.java,
//       FindOddEvenUsingPartitioningBy.java, Top2HighestPaidEmployeesPerDepartment.java,
//       Top5NamesByDepartment.java, ThirdHighestSalariedByAge.java, EmployeeManagementSystem.java
// Rust: full set of "employee stream" interview queries using iterators + HashMap.

use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Employee {
    name: &'static str,
    dept: &'static str,
    age: u32,
    salary: u64,
}

fn employees() -> Vec<Employee> {
    vec![
        Employee { name: "Alice",   dept: "Eng",  age: 30, salary: 120000 },
        Employee { name: "Bob",     dept: "Eng",  age: 26, salary: 95000  },
        Employee { name: "Carol",   dept: "Eng",  age: 35, salary: 150000 },
        Employee { name: "Dave",    dept: "Sales",age: 28, salary: 80000  },
        Employee { name: "Eve",     dept: "Sales",age: 32, salary: 85000  },
        Employee { name: "Frank",   dept: "HR",   age: 45, salary: 70000  },
        Employee { name: "Grace",   dept: "HR",   age: 25, salary: 65000  },
    ]
}

fn nth_highest(emps: &[Employee], n: usize) -> Option<u64> {
    let mut salaries: Vec<u64> = emps.iter().map(|e| e.salary).collect();
    salaries.sort_unstable_by(|a, b| b.cmp(a)); // desc
    let mut uniq = Vec::new();
    for s in salaries {
        if uniq.last() != Some(&s) {
            uniq.push(s);
        }
    }
    uniq.get(n - 1).copied()
}

fn main() {
    let emps = employees();

    println!("2nd highest salary: {:?}", nth_highest(&emps, 2));
    println!("3rd highest salary: {:?}", nth_highest(&emps, 3));

    // groupBy department
    let mut by_dept: HashMap<&str, Vec<&Employee>> = HashMap::new();
    for e in &emps {
        by_dept.entry(e.dept).or_default().push(e);
    }
    println!("\nGroup by department:");
    for (dept, list) in &by_dept {
        println!("  {}: {:?}", dept, list.iter().map(|e| e.name).collect::<Vec<_>>());
    }

    // avg salary per department (groupingBy + averaging)
    let mut avg: HashMap<&str, (u64, usize)> = HashMap::new();
    for e in &emps {
        let entry = avg.entry(e.dept).or_insert((0, 0));
        entry.0 += e.salary;
        entry.1 += 1;
    }
    println!("\nAvg salary per dept:");
    for (dept, (total, n)) in &avg {
        println!("  {}: {}", dept, total / *n as u64);
    }

    // top-2 earners per department
    let mut top: HashMap<&str, Vec<&Employee>> = HashMap::new();
    let mut sorted: Vec<&Employee> = emps.iter().collect();
    sorted.sort_by(|a, b| b.salary.cmp(&a.salary));
    for e in sorted {
        top.entry(e.dept).or_default().push(e);
    }
    println!("\nTop 2 paid per dept:");
    for (dept, list) in &top {
        let names: Vec<&str> = list.iter().take(2).map(|e| e.name).collect();
        println!("  {}: {:?}", dept, names);
    }

    // partition odd/even (partitioningBy)
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let (even, odd): (Vec<i32>, Vec<i32>) = nums.iter().partition(|&&n| n % 2 == 0);
    println!("\nPartition even/odd: {:?} / {:?}", even, odd);

    // 3rd highest salaried with age > 30
    let senior: Vec<&Employee> = emps.iter().filter(|e| e.age > 30).collect();
    let mut senior_sorted = senior.clone();
    senior_sorted.sort_by(|a, b| b.salary.cmp(&a.salary));
    println!("\n3rd highest salaried (age>30): {:?}",
             senior_sorted.get(2).map(|e| e.name));
}
