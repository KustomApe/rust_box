// 実行: cargo run -p ch01_hello --example 02_format
fn main() {
    let pi = 3.14159265;
    println!("小数点以下2桁: {:.2}", pi);
    println!("右寄せ10桁: [{:>10}]", "rust");
    println!("左寄せ10桁: [{:<10}]", "rust");
    println!("中央寄せ:   [{:^10}]", "rust");
    println!("ゼロ埋め:   {:05}", 42);
    println!("2進数: {:b}, 16進数: {:x}", 10, 255);

    // format! は出力せずに String を作る
    let s = format!("{} + {} = {}", 1, 2, 1 + 2);
    println!("{s}");
}
