// Java: BubbleSort.java, SortIntArrayUsingBubbleSorting.java, BinarySearch.java,
//       AlphabeticalSort.java, SortTwoGivenArrayAndMergeThemIntoANewArrayWithoutUsingBuiltInMethods.java,
//       MergeTwoGivenArrayAfterSortingInNewArray.java, RotateIntArrayNTimes.java
// Rust: hand-written sort, merge, binary search, rotation.

fn bubble_sort(nums: &mut [i32]) {
    let n = nums.len();
    for i in 0..n {
        for j in 0..n - i - 1 {
            if nums[j] > nums[j + 1] {
                nums.swap(j, j + 1);
            }
        }
    }
}

fn binary_search(nums: &[i32], target: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, nums.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        match nums[mid].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    None
}

// merge two sorted arrays without built-in sort
fn merge_sorted(a: &[i32], b: &[i32]) -> Vec<i32> {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::with_capacity(a.len() + b.len());
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i]);
            i += 1;
        } else {
            out.push(b[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

// rotate right by k, k may exceed len
fn rotate(nums: &mut [i32], k: usize) {
    let n = nums.len();
    if n == 0 {
        return;
    }
    let k = k % n;
    nums[..n - k].reverse();
    nums[n - k..].reverse();
    nums.reverse();
}

fn main() {
    let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
    println!("Before bubble sort: {:?}", arr);
    bubble_sort(&mut arr);
    println!("After bubble sort:  {:?}", arr);

    let sorted = [1, 3, 5, 7, 9, 11];
    println!("\nBinary search 7 in {:?} -> index {:?}", sorted, binary_search(&sorted, 7));
    println!("Binary search 8 in {:?} -> {:?}", sorted, binary_search(&sorted, 8));

    let a = [1, 4, 7, 9];
    let b = [2, 3, 8, 10, 12];
    println!("\nMerge {:?} + {:?} -> {:?}", a, b, merge_sorted(&a, &b));

    let mut rot = vec![1, 2, 3, 4, 5];
    rotate(&mut rot, 7); // larger than length
    println!("\nRotate [1,2,3,4,5] by 7 -> {:?}", rot);

    let mut words = vec!["banana", "apple", "cherry"];
    words.sort_unstable();
    println!("Alphabetical sort: {:?}", words);
}
