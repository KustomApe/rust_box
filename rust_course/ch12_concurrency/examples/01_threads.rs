// 実行: cargo run -p ch12_concurrency --example 01_threads
use std::thread;
use std::time::Duration;

fn main() {
    // スレッドを起動。戻り値は JoinHandle
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  [子スレッド] {i}");
            thread::sleep(Duration::from_millis(10));
        }
        "子スレッドの戻り値"
    });

    for i in 1..=3 {
        println!("[メイン] {i}");
        thread::sleep(Duration::from_millis(10));
    }
    // 出力の順番は実行ごとに変わりうる！

    // join で終了を待ち、戻り値を受け取る
    let result = handle.join().unwrap();
    println!("結果: {result}");

    // move クロージャ: 外の変数の所有権をスレッドに移す
    let v = vec![1, 2, 3];
    let h = thread::spawn(move || {
        println!("子スレッドが受け取った v = {v:?}");
        v.iter().sum::<i32>()
    });
    // println!("{v:?}"); // ← v はもう移動済みなのでコンパイルエラー
    println!("合計 = {}", h.join().unwrap());

    // スコープ付きスレッド: 借用したまま使える（スコープ終了時に必ず join される）
    let mut data = vec![10, 20, 30];
    thread::scope(|s| {
        s.spawn(|| println!("読み取り: {:?}", data));
        s.spawn(|| println!("長さ: {}", data.len()));
    });
    data.push(40); // スコープを抜けたので再び可変で使える
    println!("{data:?}");
}
