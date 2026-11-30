// Java: CallableRunnableExecutorService.java, ExecutorAndExecutorService.java,
//       CustomThreadPoolNoExecutors.java, CompletableFutureUsage.java,
//       CompletableFutureWithExecutorServiceUsage.java
// Rust: hand-written thread pool using mpsc + JoinHandle, plus std::thread::spawn
//       with closure captures — equivalent to Java Executors.newFixedThreadPool().

use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
};

// ---------- Job type ----------
type Job = Box<dyn FnOnce() + Send + 'static>;

// ---------- ThreadPool — Rust equivalent of Executors.newFixedThreadPool(n) ----------
struct ThreadPool {
    workers: Vec<Worker>,
    sender:  Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    /// Create a pool with `size` worker threads.
    fn new(size: usize) -> Self {
        assert!(size > 0);
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let workers = (0..size)
            .map(|id| Worker::new(id, Arc::clone(&rx)))
            .collect();
        ThreadPool { workers, sender: Some(tx) }
    }

    /// Submit a job (like ExecutorService.submit(Runnable)).
    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take()); // close channel → workers exit their loops
        for w in &mut self.workers {
            if let Some(h) = w.handle.take() {
                h.join().unwrap();
            }
        }
    }
}

struct Worker {
    _id:   usize,
    handle: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, rx: Arc<Mutex<mpsc::Receiver<Job>>>) -> Self {
        let handle = thread::spawn(move || loop {
            // .recv() blocks until a job arrives or channel closes
            match rx.lock().unwrap().recv() {
                Ok(job) => {
                    println!("  Worker-{} executing job", id);
                    job();
                }
                Err(_) => {
                    println!("  Worker-{} shutting down", id);
                    break;
                }
            }
        });
        Worker { _id: id, handle: Some(handle) }
    }
}

// ---------- Callable equivalent — return values via mpsc ----------
fn callable_example() -> Vec<i32> {
    let (tx, rx) = mpsc::channel::<i32>();
    let handles: Vec<_> = (0..5).map(|i| {
        let tx = tx.clone();
        thread::spawn(move || {
            let result = i * i; // simulate computation
            tx.send(result).unwrap();
        })
    }).collect();
    drop(tx); // close sender side
    for h in handles { h.join().unwrap(); }
    let mut results: Vec<i32> = rx.iter().collect();
    results.sort();
    results
}

// ---------- CompletableFuture equivalent: thread + channel for async result ----------
struct Future<T> {
    handle: thread::JoinHandle<T>,
}

impl<T: Send + 'static> Future<T> {
    fn supply_async<F>(f: F) -> Self
    where F: FnOnce() -> T + Send + 'static
    {
        Future { handle: thread::spawn(f) }
    }

    fn get(self) -> T { self.handle.join().unwrap() }
}

fn completable_future_example() {
    // thenApply: chain of transformations
    let f1 = Future::supply_async(|| {
        thread::sleep(std::time::Duration::from_millis(5));
        42_i32
    });
    let f2 = Future::supply_async(|| {
        thread::sleep(std::time::Duration::from_millis(3));
        100_i32
    });

    let v1 = f1.get();
    let v2 = f2.get();
    println!("  CompletableFuture results: {} + {} = {}", v1, v2, v1 + v2);
}

fn main() {
    // Fixed thread pool
    println!("1. Fixed Thread Pool (4 workers, 8 jobs):");
    {
        let pool = ThreadPool::new(4);
        for i in 0..8 {
            pool.execute(move || println!("    job-{} done", i));
        }
        // pool drops here — workers join
    }

    // Callable — return values from threads
    println!("\n2. Callable equivalents (squares 0..5 via channels):");
    println!("  Results: {:?}", callable_example());

    // CompletableFuture equivalent
    println!("\n3. CompletableFuture (async supply + get):");
    completable_future_example();

    // Single ad-hoc threads with captured values (Runnable via closure)
    println!("\n4. Runnable via closures:");
    let shared = Arc::new(Mutex::new(0_i32));
    let handles: Vec<_> = (0..5).map(|_| {
        let s = Arc::clone(&shared);
        thread::spawn(move || {
            let mut val = s.lock().unwrap();
            *val += 1;
        })
    }).collect();
    for h in handles { h.join().unwrap(); }
    println!("  Shared counter after 5 increments: {}", shared.lock().unwrap());
}
