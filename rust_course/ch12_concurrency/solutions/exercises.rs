// 第12章 模範解答

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn squares_in_threads(n: usize) -> Vec<usize> {
    let handles: Vec<_> = (0..n).map(|i| thread::spawn(move || i * i)).collect();
    // join は「スレッドの終了を待って戻り値を受け取る」
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

pub fn parallel_sum(data: Vec<i64>, n_threads: usize) -> i64 {
    if data.is_empty() {
        return 0;
    }
    let chunk_size = data.len().div_ceil(n_threads).max(1);
    let mut handles = Vec::new();
    for chunk in data.chunks(chunk_size) {
        let owned = chunk.to_vec(); // スレッドに渡すため所有権のあるコピーを作る
        handles.push(thread::spawn(move || owned.iter().sum::<i64>()));
    }
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

pub fn collect_messages(producers: usize, per_producer: usize) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for p in 0..producers {
        let tx = tx.clone();
        thread::spawn(move || {
            for i in 0..per_producer {
                tx.send(format!("p{p}-{i}")).unwrap();
            }
        });
    }
    drop(tx); // 元の送信側を閉じる。全送信側が閉じると rx のループが終わる
    let mut out: Vec<String> = rx.iter().collect();
    out.sort();
    out
}

pub fn concurrent_counter(threads: usize, increments: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::new();
    for _ in 0..threads {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..increments {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let result = *counter.lock().unwrap();
    result
}

pub fn max_per_chunk(data: &[i32], chunk_size: usize) -> Vec<i32> {
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| s.spawn(move || *chunk.iter().max().unwrap()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

pub fn pipeline(input: Vec<i32>) -> Vec<i32> {
    let (tx_in, rx_in) = mpsc::channel::<i32>();
    let (tx_mid, rx_mid) = mpsc::channel::<i32>();
    let (tx_out, rx_out) = mpsc::channel::<i32>();

    let s1 = thread::spawn(move || {
        for v in rx_in {
            tx_mid.send(v * 2).unwrap();
        }
        // ここで tx_mid が drop され、ステージ2のループが終わる
    });
    let s2 = thread::spawn(move || {
        for v in rx_mid {
            tx_out.send(v + 1).unwrap();
        }
    });

    for v in input {
        tx_in.send(v).unwrap();
    }
    drop(tx_in);

    let result: Vec<i32> = rx_out.iter().collect();
    s1.join().unwrap();
    s2.join().unwrap();
    result
}
