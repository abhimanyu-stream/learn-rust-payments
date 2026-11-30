// Java: FibonacciSeries.java, Factorial.java, FindGivenNumberIsPrimeOrNot.java,
//       FindPrimeNumbersBetween1ToN.java, SwapTwoIntegerWithoutThirdVariable.java,
//       DigitSum.java, ExcelColumnNumberLogic.java, ReverseGivenInt.java
// Rust: classic math interview programs.

fn fibonacci(n: u64) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}

fn primes_up_to(n: u64) -> Vec<u64> {
    (2..=n).filter(|&i| is_prime(i)).collect()
}

fn swap_without_temp(a: i32, b: i32) -> (i32, i32) {
    // arithmetic swap without a third variable
    let a = a + b;
    let b = a - b;
    let a = a - b;
    (a, b)
}

fn digit_sum(mut n: u64) -> u64 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

// "AB" -> 28, like Excel column letters
fn excel_column_to_number(col: &str) -> u32 {
    col.chars().fold(0, |acc, c| acc * 26 + (c.to_ascii_uppercase() as u32 - 'A' as u32 + 1))
}

fn reverse_int(n: i32) -> i32 {
    let mut n = n;
    let mut rev = 0i64;
    while n != 0 {
        rev = rev * 10 + (n % 10) as i64;
        n /= 10;
    }
    rev as i32
}

fn main() {
    print!("Fibonacci(0..10): ");
    for i in 0..10 {
        print!("{} ", fibonacci(i));
    }
    println!();

    println!("Factorial(5) = {}", factorial(5));
    println!("Is 97 prime?  {}", is_prime(97));
    println!("Is 100 prime? {}", is_prime(100));
    println!("Primes up to 30: {:?}", primes_up_to(30));

    let (a, b) = swap_without_temp(10, 25);
    println!("Swap(10,25) without temp -> a={}, b={}", a, b);

    println!("Digit sum of 9875 = {}", digit_sum(9875));
    println!("Excel column 'AB'  = {}", excel_column_to_number("AB"));
    println!("Excel column 'ZZ'  = {}", excel_column_to_number("ZZ"));
    println!("Excel column 'AAA' = {}", excel_column_to_number("AAA"));
    println!("Reverse int 1234 -> {}", reverse_int(1234));
    println!("Reverse int -321 -> {}", reverse_int(-321));
}
