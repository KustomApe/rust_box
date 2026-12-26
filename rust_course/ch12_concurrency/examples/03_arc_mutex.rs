// 実行: cargo run -p ch12_concurrency --example 03_arc_mutex
// 共有状態: Arc（スレッド安全な参照カウント）+ Mutex（排他ロック）
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            // lock() でロックを取得。MutexGuard が drop されると自動で解放
            let mut num = counter.lock().unwrap();
            *num += 1;
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock().unwrap()); // 必ず 10

    // RwLock: 読み取りは同時に何人でも、書き込みは 1 人だけ
    let config = Arc::new(RwLock::new(String::from("v1")));
    {
        let r1 = config.read().unwrap();
        let r2 = config.read().unwrap();
        println!("同時に読める: {r1} {r2}");
    }
    config.write().unwrap().push_str(" -> v2");
    println!("更新後: {}", config.read().unwrap());

    // Rc を使おうとすると…
    // let rc = std::rc::Rc::new(5);
    // thread::spawn(move || println!("{rc}"));
    // ❌ error[E0277]: `Rc<i32>` cannot be sent between threads safely
    //    → Rc は Send を実装していない。コンパイラがデータ競合を防いでくれる
}
