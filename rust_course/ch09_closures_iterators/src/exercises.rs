// 第9章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 9` でテストを通そう。
// できるだけ for ループではなくイテレータのメソッド（map / filter / sum ...）で書いてみよう。
#![allow(unused_variables, unused_mut, dead_code)]

/// 演習9-1: 関数（クロージャ）f を x に2回適用した結果を返す。
/// 例: apply_twice(|x| x + 3, 1) => 7
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    todo!()
}

/// 演習9-2: 「引数に n を足すクロージャ」を返す。
/// 例: let add5 = make_adder(5); add5(10) => 15
/// ヒント: `move` で n をクロージャの中に移す
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    // todo!() のままだと戻り値の型が推論できないので、仮のクロージャを置いている
    move |x| todo!()
}

/// 演習9-3: 呼ぶたびに 1, 2, 3, ... を返すカウンタを返す。
/// ヒント: 内部の状態を書き換えるので Fn ではなく FnMut
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || todo!()
}

/// 演習9-4: 偶数だけを取り出して2乗した Vec を返す。
/// 例: [1, 2, 3, 4] => [4, 16]
/// ヒント: iter().filter(..).map(..).collect()
pub fn squares_of_evens(v: &[i32]) -> Vec<i32> {
    todo!()
}

/// 演習9-5: 2つのスライスの内積（対応する要素の積の和）を返す。
/// 長さが違う場合は短い方に合わせる。
/// 例: [1, 2, 3]・[4, 5, 6] => 1*4 + 2*5 + 3*6 = 32
/// ヒント: zip
pub fn dot_product(a: &[i32], b: &[i32]) -> i32 {
    todo!()
}

/// 演習9-6: 各単語の先頭を大文字にした文字列を返す（単語は空白1つ区切りで返す）。
/// 例: "hello rust world" => "Hello Rust World"
/// ヒント: split_whitespace, chars(), to_uppercase(), collect::<Vec<_>>().join(" ")
pub fn capitalize_words(s: &str) -> String {
    todo!()
}

/// 演習9-7: min_len 文字以上の最初の単語を返す。見つからなければ None。
/// 例: first_long_word(&["a", "abc", "abcd"], 3) => Some("abc")
/// ヒント: find（引数は &&str になる点に注意）
pub fn first_long_word<'a>(words: &[&'a str], min_len: usize) -> Option<&'a str> {
    todo!()
}

/// 演習9-8（チャレンジ）: フィボナッチ数列 0, 1, 1, 2, 3, 5, 8, ... を無限に返すイテレータ。
pub struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Fibonacci {
    pub fn new() -> Self {
        Fibonacci { curr: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
