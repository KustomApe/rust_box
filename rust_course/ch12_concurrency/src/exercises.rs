// 第12章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 12` でテストを通そう。
#![allow(unused_variables, unused_imports)]

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

/// 演習12-1: 0..n の各 i について、スレッドを 1 本ずつ立てて i * i を計算し、
/// 結果を i の順番どおりに Vec で返す。
/// ヒント: `thread::spawn(move || ...)` の JoinHandle を Vec に溜めて、順に `join()`。
pub fn squares_in_threads(n: usize) -> Vec<usize> {
    todo!()
}

/// 演習12-2: data を n_threads 個のチャンクに分け、各スレッドで部分和を計算して合計を返す。
/// n_threads は 1 以上。data が空なら 0。
/// ヒント: チャンクの大きさは `data.len().div_ceil(n_threads)`（0 にならないよう max(1)）。
///         `chunk.to_vec()` で所有権のあるデータを作り、`move` でスレッドへ渡す。
pub fn parallel_sum(data: Vec<i64>, n_threads: usize) -> i64 {
    todo!()
}

/// 演習12-3: producers 本のスレッドがそれぞれ per_producer 個のメッセージ
/// "p{producer番号}-{連番}" をチャネルで送る。受信したものを **ソートして** 返す。
/// 例: producers=2, per_producer=2 => ["p0-0", "p0-1", "p1-0", "p1-1"]
/// ヒント: `mpsc::channel()`、送信側は `tx.clone()`。最後に元の tx を drop しないと
///         受信ループ（`for msg in rx`）が終わらない！
pub fn collect_messages(producers: usize, per_producer: usize) -> Vec<String> {
    todo!()
}

/// 演習12-4: threads 本のスレッドが共有カウンタをそれぞれ increments 回 +1 する。
/// 最終的な値を返す。
/// ヒント: `Arc<Mutex<usize>>`、`*counter.lock().unwrap() += 1`
pub fn concurrent_counter(threads: usize, increments: usize) -> usize {
    todo!()
}

/// 演習12-5: data を chunk_size ごとに分け、各チャンクの最大値を
/// スコープ付きスレッドで並列に求め、チャンク順に返す。
/// 例: ([3, 1, 4, 1, 5, 9, 2], 3) => [4, 9, 2]
/// ヒント: `thread::scope(|s| { ... s.spawn(|| ...) ... })` を使うと、
///         data を借用したままスレッドに渡せる（move やクローンが不要）。
pub fn max_per_chunk(data: &[i32], chunk_size: usize) -> Vec<i32> {
    todo!()
}

/// 演習12-6: 2 段のパイプラインを作る。
///   ステージ1（スレッド）: 受け取った値を 2 倍して次へ送る
///   ステージ2（スレッド）: 受け取った値に 1 を足して次へ送る
/// メインスレッドは input を順に流し込み、最後の結果を順番どおり集めて返す。
/// 例: [1, 2, 3] => [3, 5, 7]
/// ヒント: チャネルを 3 本（入力→S1、S1→S2、S2→出力）。
pub fn pipeline(input: Vec<i32>) -> Vec<i32> {
    todo!()
}
