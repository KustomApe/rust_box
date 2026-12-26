// 第3章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 3` でテストを通そう。
// 関数の「引数の型」に注目！ 所有権を受け取るのか、借りるのか、可変で借りるのかが書いてある。
#![allow(unused_variables)]

/// 演習3-1: 文字列を「借りて」、そのバイト長を返す。
/// 呼び出し元は呼んだあとも文字列を使い続けられる。
pub fn byte_len(s: &String) -> usize {
    todo!()
}

/// 演習3-2: 可変参照を受け取り、末尾に "!" を追加する。
/// ヒント: String::push_str または push
pub fn add_exclamation(s: &mut String) {
    todo!()
}

/// 演習3-3: 所有権を受け取り、大文字にした新しい String を返す。
/// ヒント: to_uppercase()
pub fn shout(s: String) -> String {
    todo!()
}

/// 演習3-4: 整数スライスの合計を返す。
/// &[i32] は配列にも Vec にも使える「スライス」型。
pub fn sum(nums: &[i32]) -> i32 {
    todo!()
}

/// 演習3-5: スライスの全要素を2倍にする（その場で書き換える）。
/// ヒント: for x in nums.iter_mut() { *x ... }   * は「参照先」を表す
pub fn double_all(nums: &mut [i32]) {
    todo!()
}

/// 演習3-6: 文字列の最初の単語（最初の空白より前）を返す。空白がなければ全体を返す。
/// 例: first_word("hello world") => "hello"
/// ヒント: s.find(' ') で位置を探し、&s[..i] で文字列スライスを作る
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// 演習3-7: 空白区切りで最も長い単語を返す（同じ長さなら先に出てきたもの）。
/// 空文字列なら "" を返す。
/// ヒント: s.split_whitespace() で単語を順に取り出せる
pub fn longest_word(s: &str) -> &str {
    todo!()
}

/// 演習3-8（発展）: スライスを真ん中で2つに分けて返す。長さが奇数なら後半が1つ多い。
/// 例: [1,2,3,4,5] => ([1,2], [3,4,5])
/// 戻り値も元のデータを「借りた」スライス。コピーは発生しない。
pub fn split_half(nums: &[i32]) -> (&[i32], &[i32]) {
    todo!()
}
