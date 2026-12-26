// 実行: cargo run -p ch04_structs --example 02_methods

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // 関連関数（self を取らない）: Rectangle::new(...) と呼ぶ。コンストラクタによく使う
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    // &self: 読むだけ
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // &mut self: 書き換える
    fn double_width(&mut self) {
        self.width *= 2;
    }

    // self: 所有権を受け取る（呼び出し後、元の値は使えない）
    fn into_tuple(self) -> (u32, u32) {
        (self.width, self.height)
    }

    // フィールドと同じ名前のメソッドも作れる（ゲッター）
    fn width(&self) -> u32 {
        self.width
    }
}

// impl ブロックは複数に分けてもよい
impl Rectangle {
    fn is_square(&self) -> bool {
        self.width == self.height
    }
}

fn main() {
    let mut rect = Rectangle::new(30, 50);
    println!("{rect:?} の面積 = {}", rect.area());
    println!("正方形? {}", rect.is_square());

    rect.double_width(); // 自動で (&mut rect).double_width() になる
    println!("幅を2倍: width() = {}", rect.width());

    let (w, h) = rect.into_tuple();
    println!("タプルに変換: ({w}, {h})");
    // println!("{rect:?}"); // ← エラー: rect は into_tuple でムーブ済み
}
