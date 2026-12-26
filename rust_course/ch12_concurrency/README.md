# 第12章 並行処理（thread・channel・Arc<Mutex>・scope）

## この章のゴール
- `thread::spawn` でスレッドを立て、`join` で結果を受け取れる
- `move` クロージャでスレッドに所有権を渡せる
- チャネル（`mpsc`）でスレッド間にメッセージを送れる
- `Arc<Mutex<T>>` で状態を安全に共有できる
- `thread::scope` で借用したデータを並列処理できる
- `Send` / `Sync` が「恐れない並行性（Fearless Concurrency）」を支えていることを知る

## 1. 並行処理の難しさと Rust
複数のスレッドを使うと速くなる一方、次のようなバグが起きがちです。
- **データ競合**: 2 つのスレッドが同時に同じデータを書き換える
- **デッドロック**: お互いのロック解放を待ち続ける
- **実行順序依存のバグ**: たまにしか再現しない

Rust は所有権と型システムによって、**データ競合をコンパイル時に防ぎます**。
（デッドロックやロジックの誤りまでは防げないので注意）

## 2. スレッドを作る
```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("子スレッド");
    42 // 戻り値
});
let v = handle.join().unwrap(); // 終了を待つ。v == 42
```
- メインスレッドが終わると、子スレッドは途中でも打ち切られる → `join` で待つ
- 出力の順番は **実行ごとに変わる** ことがある
- `join()` は `Result` を返す。子スレッドが panic したら `Err`

## 3. `move` クロージャ
```rust
let v = vec![1, 2, 3];
let h = thread::spawn(move || {
    println!("{v:?}"); // v の所有権はこのスレッドへ
});
```
`move` がないと「`v` を借用したいが、スレッドが `v` より長生きするかもしれない」というエラーになります
（`error[E0373]: closure may outlive the current function`）。
`thread::spawn` に渡すクロージャは `'static`（どこからも借用しない）である必要があるためです。

## 4. チャネル（メッセージパッシング）
```rust
use std::sync::mpsc;
let (tx, rx) = mpsc::channel();   // tx: 送信側, rx: 受信側

let tx2 = tx.clone();              // 送信側は複製できる（multiple producer）
thread::spawn(move || tx2.send("hello").unwrap());
drop(tx);                          // 使わない送信側は閉じる

for msg in rx {                    // 全送信側が閉じるまで受信
    println!("{msg}");
}
```
| メソッド | 動き |
|---|---|
| `tx.send(v)` | 値を送る（所有権も移る） |
| `rx.recv()` | 1 件受け取るまで待つ。全送信側が閉じたら `Err` |
| `rx.try_recv()` | 待たずに確認 |
| `for v in rx` / `rx.iter()` | 閉じるまで受け取り続ける |

⚠️ よくあるハマりどころ: **元の `tx` を drop し忘れて、受信ループが永遠に終わらない**。

### パイプライン
チャネルをつなげると、工場のライン作業のような処理が書けます。
```
main --(tx_in)--> [ステージ1: ×2] --(tx_mid)--> [ステージ2: +1] --(tx_out)--> main
```
各ステージは「受信ループが終わったら自分の送信側を drop する」ことで、終了が下流へ伝わります。

## 5. 共有状態: `Arc<Mutex<T>>`
```rust
use std::sync::{Arc, Mutex};

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];
for _ in 0..10 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        let mut n = counter.lock().unwrap(); // ロック取得（他は待たされる）
        *n += 1;
    }));                                     // n（MutexGuard）が drop → ロック解放
}
for h in handles { h.join().unwrap(); }
println!("{}", *counter.lock().unwrap());    // 10
```
- `Mutex<T>`: 一度に 1 スレッドだけが中身にアクセスできる。第11章の `RefCell` のスレッド版のようなもの
- `Arc<T>`: Atomic Reference Counted。`Rc` のスレッド安全版
- `RwLock<T>`: 読み取りは同時に複数、書き込みは 1 人だけ

| シングルスレッド | マルチスレッド |
|---|---|
| `Rc<T>` | `Arc<T>` |
| `RefCell<T>` | `Mutex<T>` / `RwLock<T>` |
| `Rc<RefCell<T>>` | `Arc<Mutex<T>>` |

## 6. スコープ付きスレッド `thread::scope`
`thread::spawn` は `'static` が必要なので、ローカル変数を借用できません。
`thread::scope` を使うと **スコープを抜ける前に必ず全スレッドが join される** ことが保証されるので、借用したまま渡せます。

```rust
let data = vec![1, 2, 3, 4];
let (left, right) = data.split_at(2);
let total = thread::scope(|s| {
    let a = s.spawn(|| left.iter().sum::<i32>());
    let b = s.spawn(|| right.iter().sum::<i32>());
    a.join().unwrap() + b.join().unwrap()
});
```
クローンや `Arc` が不要になり、コードがすっきりします。

## 7. `Send` と `Sync`
| トレイト | 意味 | 例外の例 |
|---|---|---|
| `Send` | 所有権を別スレッドへ **移動** してよい | `Rc<T>` は Send でない |
| `Sync` | `&T` を複数スレッドで **共有** してよい | `RefCell<T>` は Sync でない |

ほとんどの型は自動で実装されます。`Rc` をスレッドに渡そうとすると:
```
error[E0277]: `Rc<i32>` cannot be sent between threads safely
```
とコンパイラが止めてくれます。これが「恐れない並行性」です。

## サンプルを動かす
```sh
cargo run -p ch12_concurrency --example 01_threads
cargo run -p ch12_concurrency --example 02_channel
cargo run -p ch12_concurrency --example 03_arc_mutex
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（全 6 問）。

| 番号 | 内容 |
|---|---|
| 12-1 | `squares_in_threads`: spawn と join |
| 12-2 | `parallel_sum`: データを分割して並列に合計（`move`） |
| 12-3 | `collect_messages`: 複数の送信者からチャネルで受信 |
| 12-4 | `concurrent_counter`: `Arc<Mutex<usize>>` |
| 12-5 | `max_per_chunk`: `thread::scope` で借用したまま並列処理 |
| 12-6 | `pipeline`: チャネルをつないだ 2 段パイプライン |

```sh
../scripts/check.sh 12             # 自分の解答をテスト
../scripts/check.sh 12 --solution  # 模範解答をテスト（答え合わせ）
```

模範解答: `solutions/exercises.rs`（まずは自力で！）

💡 テストが終わらない（固まる）ときは、送信側の `drop` 忘れを疑いましょう。`Ctrl+C` で止められます。

## 確認クイズ
1. `thread::spawn` に渡すクロージャで、ローカル変数を使うときに `move` が必要になるのはなぜ？
2. 次のコードの受信ループが終わらない理由は？
   ```rust
   let (tx, rx) = mpsc::channel();
   let tx2 = tx.clone();
   thread::spawn(move || tx2.send(1).unwrap());
   for v in rx { println!("{v}"); }
   ```
3. `Rc<Mutex<i32>>` を複数スレッドで共有できる？
4. `Mutex` のロックはいつ解放される？
5. `thread::scope` を使うと、`thread::spawn` と比べて何がうれしい？

<details><summary>答え</summary>

1. スレッドが現在の関数より長生きする可能性があり、借用だと参照先が先に消えるかもしれないため。`move` で所有権ごと渡す
2. 元の `tx` がまだ生きている（drop されていない）ので、受信側は「まだ送られてくるかも」と待ち続ける。`drop(tx)` が必要
3. できない。`Rc` は `Send` ではないのでコンパイルエラー。`Arc<Mutex<i32>>` を使う
4. `lock()` が返した `MutexGuard` が drop されたとき（通常はスコープの終わり）
5. スコープの終わりで必ず join されるので、ローカル変数を借用したままスレッドに渡せる（`move`・クローン・`Arc` が不要）
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第16章 "Fearless Concurrency"
- `rustup doc --std` → `std::thread`, `std::thread::scope`, `std::sync::mpsc`, `std::sync::Arc`, `std::sync::Mutex`, `std::sync::RwLock`
- `rustup doc --std` → `std::marker::Send`, `std::marker::Sync`
