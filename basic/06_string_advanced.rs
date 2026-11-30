// Java: RunLengthEncoding.java, StringPermutations.java, FindLongestCommonPrefix.java,
//       LongestCommonPrefixFromGivenStringArray.java, IsStringMadeOfCharsInString.java,
//       SortGivenString.java, CountAndPrintAllVowelsInStringArrray.java
// Rust: advanced string programs.

fn run_length_encode(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let mut j = i;
        while j < chars.len() && chars[j] == chars[i] {
            j += 1;
        }
        out.push(chars[i]);
        out.push_str(&(j - i).to_string());
        i = j;
    }
    out
}

fn permutations(s: &str) -> Vec<String> {
    fn helper(chars: &mut Vec<char>, start: usize, out: &mut Vec<String>) {
        if start == chars.len() {
            out.push(chars.iter().collect());
            return;
        }
        for i in start..chars.len() {
            chars.swap(start, i);
            helper(chars, start + 1, out);
            chars.swap(start, i);
        }
    }
    let mut chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    helper(&mut chars, 0, &mut out);
    out
}

fn longest_common_prefix(words: &[&str]) -> String {
    match words.first() {
        None => String::new(),
        Some(first) => {
            let mut len = 0;
            'outer: for (i, c) in first.chars().enumerate() {
                for w in &words[1..] {
                    if w.chars().nth(i) != Some(c) {
                        break 'outer;
                    }
                }
                len = i + 1;
            }
            first.chars().take(len).collect()
        }
    }
}

// can `word` be built from the letters of `letters` (count-sensitive)
fn is_made_of_chars(word: &str, letters: &str) -> bool {
    let mut pool: Vec<char> = letters.chars().collect();
    for c in word.chars() {
        match pool.iter().position(|&p| p == c) {
            Some(idx) => {
                pool.remove(idx);
            }
            None => return false,
        }
    }
    true
}

fn sorted_string(s: &str) -> String {
    let mut v: Vec<char> = s.chars().collect();
    v.sort_unstable();
    v.into_iter().collect()
}

fn count_vowels(s: &str) -> (usize, usize) {
    let v = s.chars().filter(|c| "aeiouAEIOU".contains(*c)).count();
    (v, s.chars().filter(|c| c.is_alphabetic()).count() - v)
}

fn main() {
    println!("RLE(\"aaabbbccdd\") -> {}", run_length_encode("aaabbbccdd"));
    println!("RLE(\"abcd\")       -> {}", run_length_encode("abcd"));

    println!("\nPermutations of \"abc\":");
    for p in permutations("abc") {
        println!("  {}", p);
    }

    println!("\nLongest common prefix of [flower, flow, flight] -> \"{}\"",
             longest_common_prefix(&["flower", "flow", "flight"]));
    println!("LCP of [dog, racecar, car] -> \"{}\"", longest_common_prefix(&["dog", "racecar", "car"]));

    println!("\n\"rust\" made of chars in \"strur\":  {}", is_made_of_chars("rust", "strur"));
    println!("\"rust\" made of chars in \"stru\":   {}", is_made_of_chars("rust", "stru"));

    println!("\nSorted \"programming\" -> {}", sorted_string("programming"));
    let (v, c) = count_vowels("education");
    println!("Vowels/consonants in \"education\" -> {}/{}", v, c);
}
