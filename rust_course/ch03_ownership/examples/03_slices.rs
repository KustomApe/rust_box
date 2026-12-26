// 実行: cargo run -p ch03_ownership --example 03_slices
fn main() {
    // --- 文字列スライス &str ---
    let s = String::from("hello world");
    let hello: &str = &s[0..5];
    let world: &str = &s[6..];
    println!("[{hello}] [{world}]");

    // 文字列リテラルの型も &str（プログラムに埋め込まれた文字列への参照）
    let literal: &str = "I am a literal";
    println!("{literal}");

    // &String は自動で &str に変換される → 引数は &str にしておくと便利
    print_it(&s);
    print_it(literal);

    // 注意: 日本語は1文字3バイト。文字の途中で切ると panic！
    let jp = "こんにちは";
    println!("{}", &jp[0..3]); // "こ"
    // println!("{}", &jp[0..1]); // ← panic: byte index 1 is not a char boundary
    println!("文字数: {}, バイト数: {}", jp.chars().count(), jp.len());

    // --- 配列スライス &[T] ---
    let arr = [1, 2, 3, 4, 5];
    let part: &[i32] = &arr[1..4];
    println!("{part:?}"); // [2, 3, 4]

    let v = vec![10, 20, 30];
    println!("合計 = {}", total(&arr) + total(&v));
}

fn print_it(s: &str) {
    println!("print_it: {s}");
}

fn total(nums: &[i32]) -> i32 {
    let mut t = 0;
    for n in nums {
        t += n;
    }
    t
}
