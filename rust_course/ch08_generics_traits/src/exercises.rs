// 第8章 演習
// `todo!()` を消して関数・メソッドを完成させ、`../scripts/check.sh 8` でテストを通そう。
#![allow(unused_variables, dead_code)]

use std::fmt;

/// 演習8-1: スライスの中で最大の要素を返す（スライスは空でないと仮定してよい）。
/// 例: largest(&[3, 7, 2]) => 7, largest(&['a', 'z', 'm']) => 'z'
/// ヒント: `T: PartialOrd + Copy` なので `>` で比較でき、値をコピーできる。
pub fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    todo!()
}

/// ジェネリックな2つ組
#[derive(Debug, PartialEq)]
pub struct Pair<T> {
    pub first: T,
    pub second: T,
}

impl<T> Pair<T> {
    pub fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }

    /// 演習8-2: first と second を入れ替えた Pair を返す。
    pub fn swap(self) -> Pair<T> {
        todo!()
    }
}

impl<T: PartialOrd> Pair<T> {
    /// 演習8-3: 大きい方への参照を返す（等しい場合は first）。
    /// ポイント: このメソッドは `T: PartialOrd` のときだけ使える。
    pub fn larger(&self) -> &T {
        todo!()
    }
}

/// 図形を表すトレイト
pub trait Shape {
    /// 面積
    fn area(&self) -> f64;
    /// 名前（デフォルト実装あり）
    fn name(&self) -> String {
        String::from("図形")
    }
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rect {
    pub width: f64,
    pub height: f64,
}

/// 演習8-4: Circle と Rect に Shape を実装する。
/// - Circle の面積は π r²（`std::f64::consts::PI` を使う）、name は "円"
/// - Rect の面積は 幅×高さ、name はデフォルト実装のまま（"図形"）
impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
    // name をオーバーライドしよう
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        todo!()
    }
}

/// 演習8-5: トレイトオブジェクトのスライスを受け取り、面積の合計を返す。
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!()
}

/// 2次元の点
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// 演習8-6: Point に Display を実装して "(x, y)" 形式で表示できるようにする。
/// 例: Point { x: 1, y: -2 }.to_string() => "(1, -2)"
/// ヒント: write!(f, "...", ...)
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

/// 演習8-7: 2つの文字列スライスのうち長い方を返す（同じ長さなら a）。
/// ライフタイム 'a は「戻り値は a と b の両方が生きている間だけ有効」という意味。
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// 演習8-8（チャレンジ）: ジェネリックなスタック。
#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }
    /// 要素を積む
    pub fn push(&mut self, item: T) {
        todo!()
    }
    /// 一番上を取り出す（空なら None）
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
    /// 一番上を覗く（取り出さない）
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
