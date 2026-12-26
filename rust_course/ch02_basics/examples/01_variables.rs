// 実行: cargo run -p ch02_basics --example 01_variables
fn main() {
    // --- 不変と可変 ---
    let x = 5; // 変数はデフォルトで不変（immutable）
    println!("x = {x}");
    // x = 6; // ← コンパイルエラー: cannot assign twice to immutable variable

    let mut y = 5; // mut を付けると変更できる
    y += 1;
    println!("y = {y}");

    // --- シャドーイング ---
    let z = 10;
    let z = z * 2; // 同じ名前で新しい変数を作る（前の z は隠れる）
    let z = format!("z は {z}"); // 型を変えてもOK
    println!("{z}");

    // --- 定数 ---
    const MAX_POINTS: u32 = 100_000; // 型注釈が必須。_ は桁区切り
    println!("MAX_POINTS = {MAX_POINTS}");

    // --- スコープ ---
    let outer = 1;
    {
        let inner = 2;
        println!("ブロック内: outer={outer}, inner={inner}");
    }
    // println!("{inner}"); // ← エラー: inner はブロックの外では使えない
}
