// 実行: cargo run -p ch12_concurrency --example 02_channel
// メッセージパッシング: 「メモリを共有して通信する」のではなく「通信してメモリを共有する」
use std::sync::mpsc;
use std::thread;

fn main() {
    // mpsc = multiple producer, single consumer
    let (tx, rx) = mpsc::channel();

    for id in 0..3 {
        let tx = tx.clone(); // 送信側は複製できる
        thread::spawn(move || {
            for n in 0..3 {
                tx.send(format!("worker{id}: {n}")).unwrap();
            }
        });
    }
    drop(tx); // これを忘れると下のループが永遠に終わらない

    // 送信側がすべて drop されるまで受信し続ける
    for msg in rx {
        println!("受信: {msg}");
    }

    // send した値の所有権は受信側に移る
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let s = String::from("所有権ごと送る");
        tx.send(s).unwrap();
        // println!("{s}"); // ← s は送信済みなので使えない
    });
    println!("{}", rx.recv().unwrap());
}
