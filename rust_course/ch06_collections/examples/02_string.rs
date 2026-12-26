// 実行: cargo run -p ch06_collections --example 02_string
fn main() {
    // String（所有・伸縮可能）と &str（借用された文字列スライス）
    let mut s = String::from("Hello");
    s.push(',');           // 1文字追加
    s.push_str(" Rust");   // 文字列追加
    s += "!";              // + / += でも連結
    println!("{s}");

    let a = String::from("foo");
    let b = String::from("bar");
    let c = format!("{a}-{b}"); // 所有権を奪わずに連結するなら format!
    println!("{c}");

    // String は UTF-8。len() は「バイト数」
    let jp = "こんにちは";
    println!("バイト数: {}, 文字数: {}", jp.len(), jp.chars().count());

    // s[0] のようなインデックスアクセスはできない！ chars() を使う
    for ch in jp.chars() {
        print!("[{ch}]");
    }
    println!();
    // スライスはバイト位置で指定（文字の境界でないと panic）
    println!("先頭3バイト = {}", &jp[0..3]);

    // 便利メソッド
    let text = "  Rust is fun  ";
    println!("trim: '{}'", text.trim());
    println!("大文字: {}", text.to_uppercase());
    println!("置換: {}", text.replace("fun", "great"));
    println!("含む? {}", text.contains("is"));
    let words: Vec<&str> = text.split_whitespace().collect();
    println!("分割: {:?}", words);
    println!("join: {}", words.join("_"));

    // 数値との変換
    let n: i32 = "42".parse().unwrap();
    println!("parse: {}", n + 1);
    let t: String = 3.5.to_string();
    println!("to_string: {t}");
}
