// 第5章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 5` でテストを通そう。
#![allow(unused_variables)]

/// 東西南北の4方向
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

/// 図形。バリアントごとに異なるデータを持てる
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

/// アプリに届くメッセージ
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

/// 演習5-1: 反対の方向を返す。North <-> South, East <-> West
pub fn opposite(dir: Direction) -> Direction {
    todo!()
}

/// 演習5-2: 図形の面積を返す。
/// 円: π r² （std::f64::consts::PI を使う）/ 長方形: 幅×高さ / 三角形: 底辺×高さ÷2
pub fn area(shape: &Shape) -> f64 {
    todo!()
}

/// 演習5-3: 整数を分類する。match とガード（if）や範囲パターンを使ってみよう。
/// 負の数 => "negative", 0 => "zero", 1〜9 => "small", 10以上 => "large"
pub fn classify(n: i32) -> &'static str {
    todo!()
}

/// 演習5-4: 割り算。b が 0 なら None、それ以外は Some(a / b)
pub fn safe_div(a: i32, b: i32) -> Option<i32> {
    todo!()
}

/// 演習5-5: スライスの中で最初の偶数を返す。なければ None
pub fn first_even(nums: &[i32]) -> Option<i32> {
    todo!()
}

/// 演習5-6: 2つの Option<i32> の和。どちらかが None なら None
/// ヒント: match (a, b) { (Some(x), Some(y)) => ..., _ => ... } やメソッドでも可
pub fn add_options(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    todo!()
}

/// 演習5-7: メッセージを説明する文字列を返す。
/// Quit => "quit"
/// Move { x, y } => "move to (x, y)"    例: "move to (3, -4)"
/// Write(s) => "write: s"               例: "write: hello"
/// ChangeColor(r, g, b) => "#rrggbb"    16進2桁小文字 例: "#ff8000"（ヒント: {:02x}）
pub fn describe(msg: &Message) -> String {
    todo!()
}

/// 演習5-8（発展）: メッセージ列のうち Write の文字列だけを（順番通り）連結して返す。
/// if let を使ってみよう。
/// 例: [Write("ab"), Quit, Write("cd")] => "abcd"
pub fn collect_writes(msgs: &[Message]) -> String {
    todo!()
}
