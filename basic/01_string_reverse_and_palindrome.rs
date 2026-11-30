// Java: ReverseGivenString.java, isPalindromeCheck.java, ReverseWordsByStream.java,
//       ReverseKeepingSpecialCharsAtItsOwnPlace.java
// Rust equivalent of string reversal programs. Run: rustc 01_string_reverse_and_palindrome.rs

fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

fn is_palindrome(s: &str) -> bool {
    let clean: String = s.chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    clean == clean.chars().rev().collect::<String>()
}

fn reverse_words(s: &str) -> String {
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

// Reverse letters but keep special chars at their original positions
fn reverse_keeping_specials(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut result = chars.clone();
    let mut i = 0;
    let mut j = chars.len() - 1;
    while i < j {
        if !chars[i].is_alphanumeric() {
            i += 1;
        } else if !chars[j].is_alphanumeric() {
            j -= 1;
        } else {
            result.swap(i, j);
            i += 1;
            j -= 1;
        }
    }
    result.into_iter().collect()
}

fn main() {
    let input = "hello rust";
    println!("Input:               {}", input);
    println!("Reversed:            {}", reverse_string(input));
    println!("Reversed words:      {}", reverse_words("the quick brown fox"));

    println!("\nPalindrome checks:");
    println!("  \"madam\"          -> {}", is_palindrome("madam"));
    println!("  \"A man, a plan... -> {}", is_palindrome("A man, a plan, a canal: Panama"));
    println!("  \"hello\"          -> {}", is_palindrome("hello"));

    println!("\nReverse keeping specials in place:");
    println!("  \"a,b$c\" -> {}", reverse_keeping_specials("a,b$c"));
    println!("  \"Ab,c,de!\" -> {}", reverse_keeping_specials("Ab,c,de!"));
}
