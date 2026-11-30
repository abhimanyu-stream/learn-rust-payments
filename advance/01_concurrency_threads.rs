// Java: ExtendsThreadClass.java, ImplementsRunnableInterface.java, EvenOddThreadPrinter.java,
//       PrintABCLockCondition.java, AtomicIntegerExample.java, AtomicBooleanExample.java,
//       AtomicLongExample.java, SwapTwoIntegerWithoutThirdVariable.java (atomic swap)
// Rust: std::thread, Mutex, Condvar, Atomics — the same concurrency concepts.

use std::{
    sync::{atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering}, Arc, Condvar, Mutex},
    thread,
};

// ---------- 1. Basic thread spawn (Java: extends Thread / implements Runnable) ----------
fn basic_threads() {
    let handles: Vec<_> = (0..4).map(|id| {
        thread::spawn(move || {
            println!("  Thread-{} running in {:?}", id, thread::current().id());
        })
    }).collect();
    for h in handles { h.join().unwrap(); }
}

// ---------- 2. Shared counter with Mutex (like AtomicInteger with synchronized) ----------
fn mutex_counter() {
    let counter = Arc::new(Mutex::new(0_u32));
    let handles: Vec<_> = (0..10).map(|_| {
        let c = Arc::clone(&counter);
        thread::spawn(move || {
            let mut lock = c.lock().unwrap();
            *lock += 1;
        })
    }).collect();
    for h in handles { h.join().unwrap(); }
    println!("  Counter after 10 increments: {}", counter.lock().unwrap());
}

// ---------- 3. Atomic operations (Java: AtomicInteger, AtomicBool, AtomicLong) ----------
fn atomics() {
    let counter = Arc::new(AtomicUsize::new(0));
    let flag    = Arc::new(AtomicBool::new(false));
    let total   = Arc::new(AtomicI64::new(0));

    let handles: Vec<_> = (0..8).map(|i| {
        let c = Arc::clone(&counter);
        let f = Arc::clone(&flag);
        let t = Arc::clone(&total);
        thread::spawn(move || {
            c.fetch_add(1, Ordering::SeqCst);
            t.fetch_add(i as i64 * 10, Ordering::Relaxed);
            if i == 4 { f.store(true, Ordering::Release); }
        })
    }).collect();
    for h in handles { h.join().unwrap(); }
    println!("  Atomic counter={}, flag={}, total={}",
             counter.load(Ordering::SeqCst),
             flag.load(Ordering::Acquire),
             total.load(Ordering::Relaxed));
}

// ---------- 4. Even/Odd alternating threads (Java: EvenOddThreadPrinter) ----------
fn even_odd_printer() {
    const MAX: u32 = 10;
    let num   = Arc::new(Mutex::new(0_u32));
    let cvar  = Arc::new(Condvar::new());
    let is_even = Arc::new(AtomicBool::new(true));

    let (num_e, cvar_e, ie_e) = (Arc::clone(&num), Arc::clone(&cvar), Arc::clone(&is_even));
    let even_thread = thread::spawn(move || {
        loop {
            let mut lock = cvar_e.wait_while(num_e.lock().unwrap(), |n| {
                *n <= MAX && !ie_e.load(Ordering::SeqCst)
            }).unwrap();
            if *lock > MAX { break; }
            print!("Even: {} ", *lock);
            *lock += 1;
            ie_e.store(false, Ordering::SeqCst);
            cvar_e.notify_all();
        }
    });

    let (num_o, cvar_o, ie_o) = (Arc::clone(&num), Arc::clone(&cvar), Arc::clone(&is_even));
    let odd_thread = thread::spawn(move || {
        loop {
            let mut lock = cvar_o.wait_while(num_o.lock().unwrap(), |n| {
                *n <= MAX && ie_o.load(Ordering::SeqCst)
            }).unwrap();
            if *lock > MAX { break; }
            print!("Odd: {} ", *lock);
            *lock += 1;
            ie_o.store(true, Ordering::SeqCst);
            cvar_o.notify_all();
        }
    });

    even_thread.join().unwrap();
    odd_thread.join().unwrap();
    println!();
}

// ---------- 5. ABC printing with Condvar (Java: PrintABCLockCondition) ----------
fn abc_printer() {
    const CYCLES: usize = 3;
    let turn = Arc::new((Mutex::new(0_usize), Condvar::new()));

    let handles: Vec<_> = ['A', 'B', 'C'].iter().enumerate().map(|(id, &ch)| {
        let t = Arc::clone(&turn);
        thread::spawn(move || {
            for _ in 0..CYCLES {
                let mut lock = t.1.wait_while(t.0.lock().unwrap(), |v| *v % 3 != id).unwrap();
                print!("{}", ch);
                *lock += 1;
                t.1.notify_all();
            }
        })
    }).collect();

    for h in handles { h.join().unwrap(); }
    println!();
}

fn main() {
    println!("1. Basic thread spawn:");
    basic_threads();

    println!("2. Mutex shared counter:");
    mutex_counter();

    println!("3. Atomic operations:");
    atomics();

    println!("4. Even/Odd alternating threads (0-10):");
    even_odd_printer();

    println!("5. ABC printer (3 cycles):");
    abc_printer();
}
