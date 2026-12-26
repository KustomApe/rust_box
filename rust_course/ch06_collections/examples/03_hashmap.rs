// 実行: cargo run -p ch06_collections --example 03_hashmap
use std::collections::{HashMap, HashSet};

fn main() {
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 50);

    // 取得は Option
    if let Some(s) = scores.get("Blue") {
        println!("Blue: {s}");
    }

    // 上書き
    scores.insert(String::from("Blue"), 25);

    // なければ挿入
    scores.entry(String::from("Yellow")).or_insert(0);
    scores.entry(String::from("Blue")).or_insert(999); // 既にあるので変わらない

    // 走査（順序は不定！）
    for (team, score) in &scores {
        println!("{team}: {score}");
    }

    // 定番: 単語カウント
    let text = "apple banana apple cherry banana apple";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    // 表示順を固定したいときはキーをソート
    let mut keys: Vec<_> = counts.keys().collect();
    keys.sort();
    for k in keys {
        println!("{k} => {}", counts[k]);
    }

    // HashSet: 重複なしの集合
    let set: HashSet<i32> = [1, 2, 2, 3, 3, 3].into_iter().collect();
    println!("集合の要素数: {}", set.len());
    println!("2 を含む? {}", set.contains(&2));
}
