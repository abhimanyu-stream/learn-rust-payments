// Java: ProducerConsumerArrayBlockingQueue.java, ProducerConsumerLinkedBlockingQueue.java,
//       ProducerConsumerLinkedBlockingQueueSemaphore.java, BlockingQueue.java
// Rust: std::sync::mpsc channel (unbounded + bounded), plus a manual bounded channel
//       built from Mutex + Condvar — all standard library only, no external crates.

use std::{
    collections::VecDeque,
    sync::{mpsc, Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

// ---------- 1. mpsc channel — unbounded (like LinkedBlockingQueue) ----------
fn mpsc_unbounded() {
    let (tx, rx) = mpsc::channel::<String>();
    let producer = thread::spawn(move || {
        for i in 1..=5 {
            let msg = format!("item-{}", i);
            println!("  Produced: {}", msg);
            tx.send(msg).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });
    let consumer = thread::spawn(move || {
        for msg in rx {
            println!("  Consumed: {}", msg);
        }
    });
    producer.join().unwrap();
    consumer.join().unwrap();
}

// ---------- 2. mpsc::sync_channel — bounded (like ArrayBlockingQueue) ----------
fn mpsc_bounded() {
    const CAPACITY: usize = 3;
    let (tx, rx) = mpsc::sync_channel::<i32>(CAPACITY);

    let prod = thread::spawn(move || {
        for i in 0..8 {
            println!("  Sending {}", i);
            tx.send(i).unwrap(); // blocks when buffer full
        }
    });
    let cons = thread::spawn(move || {
        for _ in 0..8 {
            thread::sleep(Duration::from_millis(5));
            println!("  Received {}", rx.recv().unwrap());
        }
    });
    prod.join().unwrap();
    cons.join().unwrap();
}

// ---------- 3. Manual bounded queue with Mutex + Condvar ----------
//             Mimics ArrayBlockingQueue.put() / take() exactly
struct BoundedQueue<T> {
    buf:      Mutex<VecDeque<T>>,
    capacity: usize,
    not_full: Condvar,
    not_empty: Condvar,
}

impl<T> BoundedQueue<T> {
    fn new(capacity: usize) -> Self {
        BoundedQueue {
            buf: Mutex::new(VecDeque::new()),
            capacity,
            not_full:  Condvar::new(),
            not_empty: Condvar::new(),
        }
    }

    fn put(&self, item: T) {
        let mut buf = self.not_full
            .wait_while(self.buf.lock().unwrap(), |b| b.len() == self.capacity)
            .unwrap();
        buf.push_back(item);
        self.not_empty.notify_one();
    }

    fn take(&self) -> T {
        let mut buf = self.not_empty
            .wait_while(self.buf.lock().unwrap(), |b| b.is_empty())
            .unwrap();
        let item = buf.pop_front().unwrap();
        self.not_full.notify_one();
        item
    }
}

fn manual_bounded_queue() {
    let queue = Arc::new(BoundedQueue::new(4));

    let q_prod = Arc::clone(&queue);
    let prod = thread::spawn(move || {
        for i in 0..10 {
            q_prod.put(i);
            println!("  put({})", i);
        }
    });

    let q_cons = Arc::clone(&queue);
    let cons = thread::spawn(move || {
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(2));
            println!("  take() = {}", q_cons.take());
        }
    });

    prod.join().unwrap();
    cons.join().unwrap();
}

// ---------- 4. Multiple producers single consumer (fan-in) ----------
fn multi_producer() {
    let (tx, rx) = mpsc::channel::<String>();
    let handles: Vec<_> = (0..3).map(|id| {
        let tx = tx.clone();
        thread::spawn(move || {
            for n in 0..3 {
                tx.send(format!("P{}-msg{}", id, n)).unwrap();
            }
        })
    }).collect();
    drop(tx); // close sender side so rx loop ends
    let consumer = thread::spawn(move || {
        for msg in rx { println!("  Fan-in received: {}", msg); }
    });
    for h in handles { h.join().unwrap(); }
    consumer.join().unwrap();
}

fn main() {
    println!("1. mpsc unbounded (LinkedBlockingQueue):");
    mpsc_unbounded();

    println!("\n2. mpsc bounded cap=3 (ArrayBlockingQueue):");
    mpsc_bounded();

    println!("\n3. Manual BoundedQueue with Mutex+Condvar (ArrayBlockingQueue.put/take):");
    manual_bounded_queue();

    println!("\n4. Multiple producers / single consumer (fan-in):");
    multi_producer();
}
