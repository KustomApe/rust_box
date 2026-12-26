// 第6章 模範解答

use std::collections::HashMap;

pub fn sum_evens(nums: &[i32]) -> i32 {
    let mut sum = 0;
    for &n in nums {
        if n % 2 == 0 {
            sum += n;
        }
    }
    sum
    // 第9章で学ぶイテレータを使うと: nums.iter().filter(|n| *n % 2 == 0).sum()
}

pub fn squares(n: u32) -> Vec<u32> {
    let mut v = Vec::with_capacity(n as usize);
    for i in 1..=n {
        v.push(i * i);
    }
    v
}

pub fn remove_duplicates(nums: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for &n in nums {
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

pub fn reverse_words(s: &str) -> String {
    let mut words: Vec<&str> = s.split_whitespace().collect();
    words.reverse();
    words.join(" ")
}

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(chars.as_str());
            out
        }
    }
}

pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    map
}

pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    let mut map: HashMap<usize, Vec<String>> = HashMap::new();
    for w in words {
        map.entry(w.chars().count()).or_default().push(w.to_string());
    }
    map
}

pub fn most_frequent_char(s: &str) -> Option<char> {
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut order: Vec<char> = Vec::new(); // 初登場順
    for c in s.chars().filter(|c| !c.is_whitespace()) {
        let count = counts.entry(c).or_insert(0);
        if *count == 0 {
            order.push(c);
        }
        *count += 1;
    }
    let mut best: Option<char> = None;
    let mut best_count = 0;
    for c in order {
        let n = counts[&c];
        if n > best_count {   // 「>」なので同数なら先の文字が残る
            best = Some(c);
            best_count = n;
        }
    }
    best
}
