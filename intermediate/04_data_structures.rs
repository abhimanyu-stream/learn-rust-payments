// Java: JavaLinkedList.java, JavaStack.java, JavaQueue.java, StackCustomImplementationUsingArray.java,
//       JavaBinarySearchTree.java, InOrderRead.java, PreOrderRead.java, PostOrderRead.java,
//       BFS.java, DFS.java, ValidParentheses.java (LC 20)
// Rust: hand-written linked list, stack, queue, BST, BFS, DFS, valid parentheses.

use std::collections::VecDeque;

// ---------- Singly-Linked List ----------
type Link<T> = Option<Box<Node<T>>>;
struct Node<T> { val: T, next: Link<T> }

struct LinkedList<T> { head: Link<T>, len: usize }

impl<T: std::fmt::Debug> LinkedList<T> {
    fn new() -> Self { LinkedList { head: None, len: 0 } }

    fn push_front(&mut self, val: T) {
        let old = self.head.take();
        self.head = Some(Box::new(Node { val, next: old }));
        self.len += 1;
    }

    fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.val
        })
    }

    fn print(&self) {
        let mut cur = &self.head;
        let mut parts = Vec::new();
        while let Some(node) = cur {
            parts.push(format!("{:?}", node.val));
            cur = &node.next;
        }
        println!("[{}]", parts.join(" -> "));
    }
}

// ---------- Stack (array-backed) ----------
struct Stack<T>(Vec<T>);

impl<T: std::fmt::Debug> Stack<T> {
    fn new() -> Self { Stack(Vec::new()) }
    fn push(&mut self, v: T) { self.0.push(v) }
    fn pop(&mut self) -> Option<T> { self.0.pop() }
    fn peek(&self) -> Option<&T> { self.0.last() }
    fn is_empty(&self) -> bool { self.0.is_empty() }
}

// ---------- Valid Parentheses (LC 20) ----------
fn is_valid_parens(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' => { if stack.pop() != Some('(') { return false; } }
            ']' => { if stack.pop() != Some('[') { return false; } }
            '}' => { if stack.pop() != Some('{') { return false; } }
            _ => {}
        }
    }
    stack.is_empty()
}

// ---------- Binary Search Tree ----------
enum Bst2 { Empty, Node { val: i32, left: Box<Bst2>, right: Box<Bst2> } }

impl Bst2 {
    fn insert(self, v: i32) -> Self {
        match self {
            Bst2::Empty => Bst2::Node { val: v, left: Box::new(Bst2::Empty), right: Box::new(Bst2::Empty) },
            Bst2::Node { val, left, right } => {
                if v < val {
                    Bst2::Node { val, left: Box::new(left.insert(v)), right }
                } else if v > val {
                    Bst2::Node { val, left, right: Box::new(right.insert(v)) }
                } else {
                    Bst2::Node { val, left, right }
                }
            }
        }
    }

    fn in_order(&self) -> Vec<i32> {
        match self {
            Bst2::Empty => vec![],
            Bst2::Node { val, left, right } => {
                let mut v = left.in_order();
                v.push(*val);
                v.extend(right.in_order());
                v
            }
        }
    }

    fn pre_order(&self) -> Vec<i32> {
        match self {
            Bst2::Empty => vec![],
            Bst2::Node { val, left, right } => {
                let mut v = vec![*val];
                v.extend(left.pre_order());
                v.extend(right.pre_order());
                v
            }
        }
    }

    fn post_order(&self) -> Vec<i32> {
        match self {
            Bst2::Empty => vec![],
            Bst2::Node { val, left, right } => {
                let mut v = left.post_order();
                v.extend(right.post_order());
                v.push(*val);
                v
            }
        }
    }
}

// ---------- BFS and DFS on adjacency list ----------
fn bfs(graph: &Vec<Vec<usize>>, start: usize) -> Vec<usize> {
    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    let mut queue = VecDeque::new();
    visited[start] = true;
    queue.push_back(start);
    while let Some(node) = queue.pop_front() {
        order.push(node);
        for &n in &graph[node] {
            if !visited[n] {
                visited[n] = true;
                queue.push_back(n);
            }
        }
    }
    order
}

fn dfs(graph: &Vec<Vec<usize>>, start: usize, visited: &mut Vec<bool>, order: &mut Vec<usize>) {
    if visited[start] { return; }
    visited[start] = true;
    order.push(start);
    for &n in &graph[start] {
        dfs(graph, n, visited, order);
    }
}

fn main() {
    // Linked list
    let mut list: LinkedList<i32> = LinkedList::new();
    for v in [1, 2, 3, 4, 5] { list.push_front(v); }
    print!("Linked list: "); list.print();
    println!("pop_front -> {:?}", list.pop_front());
    print!("After pop: "); list.print();

    // Stack
    let mut stack: Stack<i32> = Stack::new();
    println!("\nStack push 10,20,30:");
    stack.push(10); stack.push(20); stack.push(30);
    let peeked = stack.peek().copied();
    let popped = stack.pop();
    println!("peek: {:?}, pop: {:?}", peeked, popped);

    // Valid parentheses
    println!("\nValid parentheses:");
    for s in ["([]{})", "([)]", "{[]}", "}{{"] {
        println!("  {:?} -> {}", s, is_valid_parens(s));
    }

    // BST traversals
    let bst = [5, 3, 7, 1, 4, 6, 8].iter()
        .fold(Bst2::Empty, |tree, &v| tree.insert(v));
    println!("\nBST with [5,3,7,1,4,6,8]:");
    println!("  in-order:   {:?}", bst.in_order());
    println!("  pre-order:  {:?}", bst.pre_order());
    println!("  post-order: {:?}", bst.post_order());

    // Graph BFS / DFS
    let graph = vec![
        vec![1, 2],    // 0
        vec![0, 3, 4], // 1
        vec![0, 5],    // 2
        vec![1],       // 3
        vec![1],       // 4
        vec![2],       // 5
    ];
    println!("\nGraph BFS from 0: {:?}", bfs(&graph, 0));
    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    dfs(&graph, 0, &mut visited, &mut order);
    println!("Graph DFS from 0: {:?}", order);
}
