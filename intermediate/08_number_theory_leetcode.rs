// LeetCode + Java catalog — number theory / math programs:
// LC 7  : Reverse Integer
// LC 9  : Palindrome Number
// LC 69 : Sqrt(x)              — Newton–Raphson (no std::f64::sqrt)
// LC 191: Number of 1 Bits     — Brian Kernighan
// LC 190: Reverse Bits
// LC 231: Power of Two
// LC 50 : Pow(x, n)            — fast exponentiation
// LC 2  : Add Two Numbers      — linked-list arithmetic
// Java: FindGivenNumberIsPrimeOrNot, DigitSum, ExcelColumnNumberLogic (covered in basic/05)

// ---------- LC 7 — Reverse Integer (overflow-safe) ----------
fn reverse_integer(x: i32) -> i32 {
    let mut x = x;
    let mut rev: i64 = 0;
    while x != 0 {
        rev = rev * 10 + (x % 10) as i64;
        x /= 10;
    }
    if rev > i32::MAX as i64 || rev < i32::MIN as i64 { 0 } else { rev as i32 }
}

// ---------- LC 9 — Palindrome Number ----------
fn is_palindrome_number(x: i32) -> bool {
    if x < 0 { return false; }
    let s = x.to_string();
    s == s.chars().rev().collect::<String>()
}

// ---------- LC 69 — Integer Sqrt (Newton–Raphson) ----------
fn my_sqrt(x: u64) -> u64 {
    if x < 2 { return x; }
    let mut r = x / 2;
    loop {
        let next = (r + x / r) / 2;
        if next >= r { return r; }
        r = next;
    }
}

// ---------- LC 191 — Number of 1 Bits ----------
fn hamming_weight(mut n: u32) -> u32 {
    let mut count = 0;
    while n != 0 {
        n &= n - 1; // Brian Kernighan: clears lowest set bit
        count += 1;
    }
    count
}

// ---------- LC 190 — Reverse Bits ----------
fn reverse_bits(mut n: u32) -> u32 {
    let mut rev = 0u32;
    for _ in 0..32 {
        rev = (rev << 1) | (n & 1);
        n >>= 1;
    }
    rev
}

// ---------- LC 231 — Power of Two ----------
fn is_power_of_two(n: i32) -> bool {
    n > 0 && (n & (n - 1)) == 0
}

// ---------- LC 50 — Pow(x, n) fast exponentiation ----------
fn my_pow(mut base: f64, mut exp: i64) -> f64 {
    if exp < 0 { base = 1.0 / base; exp = -exp; }
    let mut result = 1.0f64;
    while exp > 0 {
        if exp % 2 == 1 { result *= base; }
        base *= base;
        exp /= 2;
    }
    result
}

// ---------- GCD / LCM (extra utility) ----------
fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }
fn lcm(a: u64, b: u64) -> u64 { a / gcd(a, b) * b }

// ---------- Count set bits in range ----------
fn count_bits_range(n: u32) -> Vec<u32> {
    // DP: dp[i] = dp[i >> 1] + (i & 1)
    let mut dp = vec![0u32; (n + 1) as usize];
    for i in 1..=n as usize { dp[i] = dp[i >> 1] + (i & 1) as u32; }
    dp
}

fn main() {
    println!("LC 7  reverse_integer(123)       = {}", reverse_integer(123));
    println!("LC 7  reverse_integer(-123)      = {}", reverse_integer(-123));
    println!("LC 7  reverse_integer(1534236469)= {} (overflow→0)", reverse_integer(1534236469));

    println!("LC 9  palindrome_number(121)  = {}", is_palindrome_number(121));
    println!("LC 9  palindrome_number(-121) = {}", is_palindrome_number(-121));
    println!("LC 9  palindrome_number(10)   = {}", is_palindrome_number(10));

    println!("LC 69 sqrt(16) = {}", my_sqrt(16));
    println!("LC 69 sqrt(8)  = {}", my_sqrt(8));

    println!("LC 191 hamming_weight(11)         = {} (00001011₂)", hamming_weight(11));
    println!("LC 191 hamming_weight(0b10000000) = {}", hamming_weight(0b10000000_00000000_00000000_00000001));

    println!("LC 190 reverse_bits(43261596)     = {}", reverse_bits(43261596));

    for n in [1, 2, 3, 4, 16, 1024] {
        println!("LC 231 is_power_of_two({:4}) = {}", n, is_power_of_two(n));
    }

    println!("LC 50  pow(2.0, 10)   = {}", my_pow(2.0, 10));
    println!("LC 50  pow(2.0, -2)   = {}", my_pow(2.0, -2));
    println!("LC 50  pow(0.44, 2)   = {:.4}", my_pow(0.44, 2));

    println!("GCD(48, 18) = {}", gcd(48, 18));
    println!("LCM(12, 15) = {}", lcm(12, 15));

    println!("Count bits 0..=5: {:?}", count_bits_range(5));
}
