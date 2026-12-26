// 実行: cargo run -p ch08_generics_traits --example 01_generics

// T は「何かの型」を表す型パラメータ。
// `T: PartialOrd` は「T は大小比較できる型に限る」というトレイト境界。
fn max_of<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// ジェネリックな構造体
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// 特定の型にだけメソッドを生やすこともできる
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn main() {
    println!("{}", max_of(3, 10)); // i32
    println!("{}", max_of(2.5, 1.0)); // f64
    println!("{}", max_of('a', 'b')); // char

    let p_int = Point { x: 1, y: 2 };
    let p_f = Point { x: 3.0, y: 4.0 };
    println!("{:?} x={}", p_int, p_int.x());
    println!("{:?} 原点からの距離={}", p_f, p_f.distance_from_origin());

    // 標準ライブラリもジェネリクスだらけ
    let v: Vec<String> = vec!["a".into()];
    let o: Option<i32> = Some(5);
    println!("{v:?} {o:?}");
}
