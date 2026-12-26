// 実行: cargo run -p ch02_basics --example 02_types
fn main() {
    // --- 整数 ---
    let a: i32 = -42; // 符号あり 32bit（整数のデフォルト）
    let b: u8 = 255; // 符号なし 8bit (0〜255)
    let c: i64 = 9_000_000_000;
    let d: usize = 10; // 配列の添字などに使う（環境依存のサイズ）
    println!("i32={a}, u8={b}, i64={c}, usize={d}");
    println!("u8 の範囲: {}〜{}", u8::MIN, u8::MAX);

    // オーバーフローを安全に扱うメソッド
    println!("checked_add: {:?}", b.checked_add(1)); // None
    println!("wrapping_add: {}", b.wrapping_add(1)); // 0
    println!("saturating_add: {}", b.saturating_add(1)); // 255

    // --- 浮動小数点 ---
    let f = 2.5; // f64（デフォルト）
    let g: f32 = 1.5;
    println!("f64={f}, f32={g}");

    // --- 型変換は as で明示的に ---
    let n = 7;
    println!("7 / 2 = {}", n / 2); // 整数の割り算は切り捨て → 3
    println!("7.0 / 2.0 = {}", n as f64 / 2.0); // 3.5

    // --- bool と char ---
    let t: bool = true;
    let heart: char = '❤'; // char は Unicode 1文字（4バイト）
    println!("bool={t}, char={heart}");

    // --- タプル ---
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (x, y, z) = tup; // 分解（destructuring）
    println!("x={x}, y={y}, z={z}, tup.0={}", tup.0);

    // --- 配列（固定長・同じ型）---
    let arr = [1, 2, 3, 4, 5];
    let zeros = [0; 3]; // [0, 0, 0]
    println!("arr[0]={}, 長さ={}, zeros={:?}", arr[0], arr.len(), zeros);
}
