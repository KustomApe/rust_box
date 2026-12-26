// 実行: cargo run -p ch03_ownership --example 01_move_clone
fn main() {
    // --- Copy 型（整数など）はコピーされる ---
    let a = 5;
    let b = a; // a の値がコピーされる
    println!("a={a}, b={b}"); // 両方使える

    // --- String はムーブ（所有権の移動）---
    let s1 = String::from("hello");
    let s2 = s1; // 所有権が s1 → s2 に移動
    // println!("{s1}"); // ← エラー E0382: borrow of moved value: `s1`
    println!("s2={s2}");

    // --- clone で明示的に深いコピー ---
    let s3 = s2.clone();
    println!("s2={s2}, s3={s3}"); // 両方使える

    // --- 関数に渡すとムーブ ---
    let s4 = String::from("world");
    takes_ownership(s4);
    // println!("{s4}"); // ← エラー: s4 はムーブ済み

    // --- 関数から返すと所有権が戻ってくる ---
    let s5 = gives_ownership();
    let s6 = takes_and_gives_back(s5);
    println!("s6={s6}");

    // --- スコープを抜けると drop（解放）される ---
    {
        let temp = String::from("一時的");
        println!("{temp} を使用中");
    } // ← ここで temp は自動的に解放される
}

fn takes_ownership(s: String) {
    println!("受け取った: {s}");
} // s はここで解放

fn gives_ownership() -> String {
    String::from("あげる")
}

fn takes_and_gives_back(s: String) -> String {
    s
}
