// 実行: cargo run -p ch07_errors --example 01_panic
// 環境変数でバックトレースを表示: RUST_BACKTRACE=1 cargo run -p ch07_errors --example 01_panic

fn get_item(v: &[i32], i: usize) -> i32 {
    // 範囲外アクセスは「回復不能なバグ」として panic する
    v[i]
}

fn main() {
    let v = vec![1, 2, 3];
    println!("v[1] = {}", get_item(&v, 1));

    // 明示的に panic させることもできる
    let debug_mode = false;
    if debug_mode {
        panic!("想定外の状態です");
    }

    // unwrap / expect も失敗すると panic
    let n: i32 = "123".parse().expect("数値であるはず");
    println!("n = {n}");

    println!("次の行で panic します…");
    let _ = get_item(&v, 99); // ← ここでプログラムが停止する
    println!("この行は実行されない");
}
