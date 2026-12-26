// 実行: cargo run -p ch01_hello --example 01_hello
fn main() {
    // println! は「マクロ」。名前の後ろの ! が目印。
    println!("Hello, Rust!");

    // {} にあとの値が埋め込まれる
    let name = "Ferris";
    println!("こんにちは、{}さん", name);
    // 変数名を直接 {} の中に書くこともできる（Rust 2021〜）
    println!("こんにちは、{name}さん");

    // {:?} はデバッグ表示。配列などをそのまま出力できる
    let nums = [1, 2, 3];
    println!("{:?}", nums);

    // eprintln! は標準エラー出力へ
    eprintln!("これはエラー出力です");
}
