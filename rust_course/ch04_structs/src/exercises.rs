// 第4章 演習
// 構造体の定義はすでに書いてあります。impl ブロック内の `todo!()` を埋めよう。
// テスト: `../scripts/check.sh 4`
#![allow(unused_variables, dead_code)]

// ------------------------------------------------------------
// 演習4-1〜4-3: 長方形
// ------------------------------------------------------------
#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// 演習4-1: 面積を返す。
    pub fn area(&self) -> u32 {
        todo!()
    }

    /// 演習4-2: self が other を（回転させずに）完全に収められるなら true。
    /// 幅も高さも self の方が大きい（等しくてもOK）ことが条件。
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        todo!()
    }

    /// 演習4-3: 関連関数。一辺 size の正方形を作る。
    /// 呼び出し方: Rectangle::square(5)
    pub fn square(size: u32) -> Self {
        todo!()
    }
}

// ------------------------------------------------------------
// 演習4-4: 2次元の点
// ------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// 演習4-4: 2点間の距離を返す。√((x1-x2)² + (y1-y2)²)
    /// ヒント: f64 には .sqrt() と .powi(2) がある
    pub fn distance(&self, other: &Point) -> f64 {
        todo!()
    }
}

// ------------------------------------------------------------
// 演習4-5: カウンター（&mut self を使う）
// ------------------------------------------------------------
#[derive(Debug)]
pub struct Counter {
    count: u32, // pub ではないので外から直接触れない（カプセル化）
}

impl Counter {
    /// 演習4-5a: count = 0 の Counter を作る。
    pub fn new() -> Self {
        todo!()
    }

    /// 演習4-5b: count を 1 増やす。
    pub fn increment(&mut self) {
        todo!()
    }

    /// 演習4-5c: 現在の count を返す。
    pub fn get(&self) -> u32 {
        todo!()
    }

    /// 演習4-5d: count を 0 に戻す。
    pub fn reset(&mut self) {
        todo!()
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------
// 演習4-6: 銀行口座
// ------------------------------------------------------------
#[derive(Debug)]
pub struct BankAccount {
    pub owner: String,
    balance: u64,
}

impl BankAccount {
    /// 演習4-6a: 残高 0 の口座を作る。owner は &str から String に変換して保持する。
    pub fn new(owner: &str) -> Self {
        todo!()
    }

    /// 演習4-6b: 残高を返す。
    pub fn balance(&self) -> u64 {
        todo!()
    }

    /// 演習4-6c: 入金する。
    pub fn deposit(&mut self, amount: u64) {
        todo!()
    }

    /// 演習4-6d: 出金する。残高が足りれば引き落として true、足りなければ何もせず false。
    pub fn withdraw(&mut self, amount: u64) -> bool {
        todo!()
    }
}

// ------------------------------------------------------------
// 演習4-7: タプル構造体
// ------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

impl Color {
    /// 演習4-7: "#rrggbb" 形式（小文字16進数）の文字列を返す。
    /// 例: Color(255, 0, 128).to_hex() => "#ff0080"
    /// ヒント: format!("{:02x}", n) で2桁ゼロ埋めの16進数になる。フィールドは self.0, self.1, self.2
    pub fn to_hex(&self) -> String {
        todo!()
    }
}

// ------------------------------------------------------------
// 演習4-8（発展）: self を消費するメソッド
// ------------------------------------------------------------
impl Rectangle {
    /// 演習4-8: 幅と高さを factor 倍した新しい長方形を返す（self の所有権を受け取る）。
    /// ヒント: 構造体更新記法や Self { ... } を使う
    pub fn scale(self, factor: u32) -> Rectangle {
        todo!()
    }
}
