// 第2章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 2` でテストを通そう。
#![allow(unused_variables)]

/// 演習2-1: 摂氏(°C)を華氏(°F)に変換する。 F = C × 9 / 5 + 32
/// 例: celsius_to_fahrenheit(100.0) => 212.0
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    todo!()
}

/// 演習2-2: 整数が偶数なら true を返す。
/// ヒント: 剰余演算子 %
pub fn is_even(n: i32) -> bool {
    todo!()
}

/// 演習2-3: 3つの整数のうち最大のものを返す。
/// ヒント: if 式。標準ライブラリの max は使わずに書いてみよう
pub fn max_of_three(a: i32, b: i32, c: i32) -> i32 {
    todo!()
}

/// 演習2-4: 点数から評価を返す。
/// 90以上 => 'A', 80以上 => 'B', 70以上 => 'C', 60以上 => 'D', それ未満 => 'F'
pub fn grade(score: u32) -> char {
    todo!()
}

/// 演習2-5: 1 から n までの合計を返す（n = 0 なら 0）。
/// ヒント: for i in 1..=n
pub fn sum_to(n: u64) -> u64 {
    todo!()
}

/// 演習2-6: n の階乗 (n!) を返す。0! = 1。
/// ヒント: loop / while / for どれでもOK
pub fn factorial(n: u64) -> u64 {
    todo!()
}

/// 演習2-7: FizzBuzz。
/// 3の倍数なら "Fizz"、5の倍数なら "Buzz"、両方なら "FizzBuzz"、それ以外は数字そのもの。
/// 例: fizzbuzz(15) => "FizzBuzz", fizzbuzz(7) => "7"
/// ヒント: 数値→文字列は n.to_string()
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// 演習2-8（発展）: n 番目のフィボナッチ数を返す。fib(0)=0, fib(1)=1, fib(n)=fib(n-1)+fib(n-2)
/// 再帰でもループでもOK。ループ版なら fib(90) も一瞬で計算できる。
pub fn fibonacci(n: u32) -> u64 {
    todo!()
}
