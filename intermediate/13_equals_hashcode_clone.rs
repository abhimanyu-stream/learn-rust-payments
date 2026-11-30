// Java: EqualsHashCodeContract.java, DifferenceBetweenEqualEqualAndEquals.java,
//       CloneExample.java, DeepCopyVsShallowCopy.java (std), EmployeeCloneUsingCloneable.java,
//       ShallowCloningCollegeCloneableTeacher.java, DeepCloningCollegeCloneableTeacher.java
// Rust: PartialEq/Eq, Hash, Clone/Copy — the full equivalents of Java's
//       equals()/hashCode()/clone() contract, with deep vs shallow copy examples.

use std::collections::HashMap;

// ── 1. PartialEq + Eq + Hash  ≈  equals() + hashCode() contract ──────────────
#[derive(Debug, Clone)]
struct Employee {
    id:         u32,
    name:       String,
    department: String,
    salary:     f64,
}

// Custom PartialEq — equality based on `id` only (like Java equals)
impl PartialEq for Employee {
    fn eq(&self, other: &Self) -> bool { self.id == other.id }
}
impl Eq for Employee {}

// Custom Hash — MUST be consistent with PartialEq
impl std::hash::Hash for Employee {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

// ── 2. Copy type (stack-only, implicit copy like Java primitives) ─────────────
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point { x: f64, y: f64 }

// ── 3. Deep clone (Cloneable equivalent) ─────────────────────────────────────
#[derive(Debug, Clone)]   // derive Clone = deep clone (like implementing Cloneable properly)
struct Address { city: String, zip: String }

#[derive(Debug, Clone)]
struct Person {
    name:    String,
    age:     u32,
    address: Address,   // heap-allocated — derived Clone makes a deep copy
}

// ── 4. Manual Clone (custom deep copy logic) ─────────────────────────────────
#[derive(Debug)]
struct Department {
    name:      String,
    employees: Vec<Employee>,
}

impl Clone for Department {
    fn clone(&self) -> Self {
        println!("     [deep clone] Department '{}'", self.name);
        Department {
            name:      self.name.clone(),
            employees: self.employees.clone(), // Vec<Employee>.clone() = deep
        }
    }
}

// ── 5. Shallow copy simulation via Arc (shared ownership) ────────────────────
use std::sync::Arc;

#[derive(Debug)]
struct College {
    name:    String,
    address: Arc<Address>,  // shared — like Java shallow clone (same ref)
}

impl College {
    fn shallow_clone(&self) -> Self {
        College {
            name:    self.name.clone(),
            address: Arc::clone(&self.address),  // same Arc — shallow
        }
    }
    fn deep_clone(&self) -> Self {
        College {
            name:    self.name.clone(),
            address: Arc::new((*self.address).clone()), // new allocation — deep
        }
    }
}

fn main() {
    // PartialEq / Eq
    println!("1. PartialEq / Eq (equals contract):");
    let e1 = Employee { id: 1, name: "Alice".into(), department: "Eng".into(), salary: 90000.0 };
    let e2 = Employee { id: 1, name: "Alice Jr.".into(), department: "Sales".into(), salary: 50000.0 };
    let e3 = Employee { id: 2, name: "Bob".into(),   department: "Eng".into(), salary: 80000.0 };
    println!("   e1 == e2 (same id=1): {}", e1 == e2);
    println!("   e1 == e3 (diff id):   {}", e1 == e3);

    // Use as HashMap key (requires Hash + Eq)
    let mut salaries: HashMap<Employee, f64> = HashMap::new();
    salaries.insert(e1.clone(), e1.salary);
    salaries.insert(e3.clone(), e3.salary);
    println!("   HashMap lookup by id=1: {:?}", salaries.get(&e2).map(|s| s)); // e2 has id=1

    // ── Copy type
    println!("\n2. Copy (primitive-like, no .clone() needed):");
    let p1 = Point { x: 1.0, y: 2.0 };
    let p2 = p1;        // implicit copy — p1 still valid (Java primitive behaviour)
    println!("   p1 (still valid after copy): {:?}", p1);
    println!("   p2 (copy): {:?}", p2);

    // ── Deep clone via derive
    println!("\n3. Deep clone (Cloneable):");
    let person = Person {
        name: "Dave".into(), age: 30,
        address: Address { city: "Pune".into(), zip: "411001".into() },
    };
    let mut clone = person.clone();
    clone.address.city = "Mumbai".into();
    println!("   original address: {:?}", person.address);
    println!("   clone address:    {:?}", clone.address);
    println!("   independent? {}", person.address.city != clone.address.city);

    // ── Manual Clone with custom logic
    println!("\n4. Manual Clone (Department):");
    let dept = Department {
        name: "Engineering".into(),
        employees: vec![e1.clone(), e3.clone()],
    };
    let dept_clone = dept.clone();
    println!("   original: {} employees={}", dept.name, dept.employees.len());
    println!("   clone:    {} employees={}", dept_clone.name, dept_clone.employees.len());

    // ── Shallow vs Deep with Arc
    println!("\n5. Shallow vs Deep clone (Arc):");
    let college = College {
        name: "VJTI".into(),
        address: Arc::new(Address { city: "Mumbai".into(), zip: "400019".into() }),
    };
    let shallow = college.shallow_clone();
    let deep    = college.deep_clone();
    println!("   shallow same address ptr? {}", Arc::ptr_eq(&college.address, &shallow.address));
    println!("   deep    same address ptr? {}", Arc::ptr_eq(&college.address, &deep.address));
    println!("   deep address city: {}", deep.address.city);
}
