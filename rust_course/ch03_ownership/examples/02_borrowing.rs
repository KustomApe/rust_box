// 実行: cargo run -p ch03_ownership --example 02_borrowing
fn main() {
    // --- 不変参照 & : 読むだけ借りる ---
    let s = String::from("hello");
    let len = calc_len(&s);
    println!("'{s}' の長さは {len}"); // s はまだ使える

    // 不変参照は同時にいくつでもOK
    let r1 = &s;
    let r2 = &s;
    println!("r1={r1}, r2={r2}");

    // --- 可変参照 &mut : 書き換えるために借りる ---
    let mut t = String::from("hello");
    change(&mut t);
    println!("t={t}");

    // 可変参照は同時に1つだけ
    let m1 = &mut t;
    m1.push_str("!!");
    // let m2 = &mut t; // ← m1 を後で使うならエラー E0499
    println!("m1={m1}"); // m1 の最後の使用
    let m2 = &mut t; // m1 はもう使われないのでOK（NLL: Non-Lexical Lifetimes）
    m2.push('?');
    println!("t={t}");
}

fn calc_len(s: &String) -> usize {
    s.len()
}

fn change(s: &mut String) {
    s.push_str(", world");
}
