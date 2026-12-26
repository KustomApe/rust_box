// 第6章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 6` でテストを通そう。
#![allow(unused_variables)]

use std::collections::HashMap;

// ---------- Vec ----------

/// 演習6-1: スライス内の偶数の合計を返す。
/// 例: [1, 2, 3, 4] => 6
pub fn sum_evens(nums: &[i32]) -> i32 {
    todo!()
}

/// 演習6-2: 1 から n までの各数の2乗を並べた Vec を返す。
/// 例: 4 => [1, 4, 9, 16]、0 => []
pub fn squares(n: u32) -> Vec<u32> {
    todo!()
}

/// 演習6-3: 重複を取り除いた Vec を返す。最初に現れた順序を保つこと。
/// 例: [3, 1, 3, 2, 1] => [3, 1, 2]
/// ヒント: 新しい Vec を作り、contains で既にあるか確認（HashSet を使っても良い）
pub fn remove_duplicates(nums: &[i32]) -> Vec<i32> {
    todo!()
}

// ---------- String ----------

/// 演習6-4: 単語（空白区切り）の順番を逆にして、半角スペース1つで連結した文字列を返す。
/// 例: "hello  rust world" => "world rust hello"
/// ヒント: split_whitespace, collect::<Vec<_>>, reverse, join
pub fn reverse_words(s: &str) -> String {
    todo!()
}

/// 演習6-5: 先頭の1文字を大文字にして返す。空文字列なら空文字列。
/// 例: "rust" => "Rust"、"élan" => "Élan"
/// ヒント: chars() で最初の char を取り出し、to_uppercase() を使う
pub fn capitalize(s: &str) -> String {
    todo!()
}

// ---------- HashMap ----------

/// 演習6-6: 単語ごとの出現回数を数える。単語は空白区切り・小文字に変換して数えること。
/// 例: "the cat The dog" => {"the": 2, "cat": 1, "dog": 1}
/// ヒント: entry(...).or_insert(0)
pub fn word_count(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// 演習6-7: 単語を文字数（chars().count()）ごとにグループ分けする。
/// 各グループ内は元の順序を保つこと。
/// 例: ["a", "bb", "c"] => {1: ["a", "c"], 2: ["bb"]}
pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    todo!()
}

/// 演習6-8（発展）: 最も多く出現する文字を返す（空白は数えない）。
/// 同数のときは文字列中で先に現れた文字を返す。文字がなければ None。
/// 例: "hello world" => Some('l')、"abab" => Some('a')、"" => None
pub fn most_frequent_char(s: &str) -> Option<char> {
    todo!()
}
