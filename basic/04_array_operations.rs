// Java: FindSecondLargestNumberInArray.java, FindMissingNumberInArray.java, MoveZeros.java (LC 283),
//       FindFirstAndLastOccouranceOfElementGivenArray.java, FindRepeatedElement.java,
//       FindHighestSecondHighestWithoutStream.java, FindMostRepeatedValueInArrayUsingStreamAPI.java
// Rust: core array interview operations.

use std::collections::HashMap;

fn second_largest(nums: &[i32]) -> Option<i32> {
    let mut largest: Option<i32> = None;
    let mut second: Option<i32> = None;
    for &n in nums {
        match largest {
            Some(l) if n > l => {
                second = largest;
                largest = Some(n);
            }
            Some(l) if n < l && (second.is_none() || n > second.unwrap()) => second = Some(n),
            None => largest = Some(n),
            _ => {}
        }
    }
    second
}

fn find_missing(nums: &[i32]) -> i32 {
    let n = nums.len() as i32 + 1;
    let expected_sum = n * (n + 1) / 2;
    expected_sum - nums.iter().sum::<i32>()
}

fn move_zeros(nums: &mut Vec<i32>) {
    let mut write = 0;
    for read in 0..nums.len() {
        if nums[read] != 0 {
            nums.swap(write, read);
            write += 1;
        }
    }
}

fn first_and_last(nums: &[i32], target: i32) -> (Option<usize>, Option<usize>) {
    (nums.iter().position(|&n| n == target),
     nums.iter().rposition(|&n| n == target))
}

fn first_repeated(nums: &[i32]) -> Option<i32> {
    let mut seen = std::collections::HashSet::new();
    for &n in nums {
        if !seen.insert(n) {
            return Some(n);
        }
    }
    None
}

fn most_repeated(nums: &[i32]) -> Option<i32> {
    let mut map = HashMap::new();
    for &n in nums {
        *map.entry(n).or_insert(0) += 1;
    }
    map.into_iter().max_by_key(|(_, c)| *c).map(|(n, _)| n)
}

fn main() {
    let nums = [12, 35, 1, 10, 34, 1];
    println!("Array: {:?}", nums);
    println!("Second largest:  {:?}", second_largest(&nums));
    println!("Smallest:       {}", *nums.iter().min().unwrap());

    let with_missing = [1, 2, 4, 5, 6];
    println!("\nMissing in {:?} -> {}", with_missing, find_missing(&with_missing));

    let mut zeros = vec![0, 1, 0, 3, 12];
    move_zeros(&mut zeros);
    println!("\nMove zeros [0,1,0,3,12] -> {:?}", zeros);

    let arr = [1, 2, 3, 3, 3, 4, 5];
    let (f, l) = first_and_last(&arr, 3);
    println!("\nFirst/last index of 3 in {:?} -> {:?} / {:?}", arr, f, l);

    let reps = [5, 3, 5, 2, 3, 5];
    println!("First repeated in {:?} -> {:?}", reps, first_repeated(&reps));
    println!("Most repeated   in {:?} -> {:?}", reps, most_repeated(&reps));
}
