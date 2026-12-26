// 実行: cargo run -p ch05_enums --example 03_while_let
fn main() {
    // while let: パターンにマッチする間ループ
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("pop: {top}");
    }

    // matches! マクロ: パターンにマッチするかを bool で
    let c = 'g';
    println!("{c} は小文字英字? {}", matches!(c, 'a'..='z'));

    // タプルや構造体の分解も match でできる
    let point = (0, 5);
    match point {
        (0, 0) => println!("原点"),
        (0, y) => println!("y 軸上 (y = {y})"),
        (x, 0) => println!("x 軸上 (x = {x})"),
        (x, y) => println!("({x}, {y})"),
    }
}
