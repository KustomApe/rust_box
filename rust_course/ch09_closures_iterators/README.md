# 第9章 クロージャとイテレータ

## この章のゴール
- クロージャを作り、関数に渡したり関数から返したりできる
- `Fn` / `FnMut` / `FnOnce` の違いがわかる
- `map` / `filter` / `collect` などのイテレータアダプタでデータを加工できる
- `Iterator` トレイトを実装して自作イテレータを作れる

## 1. クロージャ

クロージャは **その場で作れる無名関数** です。

```rust
let double = |x: i32| x * 2;   // |引数| 本体
let add = |a, b| a + b;        // 型は推論できることが多い
let greet = || {               // 複数行なら {}
    println!("hi");
};
println!("{}", double(4));     // 8
```

### 環境のキャプチャ
普通の `fn` と違い、クロージャは **周りの変数を使える** のが最大の特徴です。

```rust
let offset = 100;
let shift = |x| x + offset;    // offset をキャプチャ
println!("{}", shift(1));      // 101
```

### Fn / FnMut / FnOnce
キャプチャした変数をどう使うかで、クロージャが実装するトレイトが決まります。

| トレイト | キャプチャした値を… | 呼べる回数 | 例 |
|---|---|---|---|
| `Fn` | 読むだけ（`&T`） | 何回でも | `\|x\| x + offset` |
| `FnMut` | 書き換える（`&mut T`） | 何回でも（要 `mut`） | `\|x\| total += x` |
| `FnOnce` | 消費する（`T`） | 1回だけ | `move \|\| name`（name を返す） |

`Fn` ⊂ `FnMut` ⊂ `FnOnce` の関係なので、`FnOnce` を受け取る関数には何でも渡せます。

### move
`move` を付けると、参照ではなく **所有権ごと** クロージャに移します。クロージャを関数から返すときやスレッドに渡すとき（第12章）に必要です。

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n      // n をクロージャに移す（関数を抜けても使える）
}
let add5 = make_adder(5);
add5(10); // 15
```

### クロージャを受け取る関数

```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
// または
fn apply2(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }
```

## 2. イテレータ

イテレータは「**次の要素を1つずつ返すもの**」です。`for` ループも実はイテレータで動いています。

```rust
let v = vec![1, 2, 3];
v.iter()        // &i32 を返す（借用）
v.iter_mut()    // &mut i32 を返す（書き換え用）
v.into_iter()   // i32 を返す（v を消費）
```

### アダプタ（加工）と消費メソッド

```rust
let result: Vec<i32> = v.iter()
    .filter(|&&x| x % 2 == 1)   // 奇数だけ
    .map(|x| x * 10)            // 10倍
    .collect();                 // Vec にまとめる  → [10, 30]
```

> 💡 イテレータは **怠惰（lazy）** です。`map` や `filter` を書いただけでは何も起きず、`collect` / `sum` / `for` などで **消費** されたときに初めて実行されます。

よく使うメソッド:

| 種類 | メソッド | 説明 |
|---|---|---|
| アダプタ | `map(f)` | 各要素を変換 |
| | `filter(f)` | 条件を満たすものだけ |
| | `enumerate()` | `(インデックス, 要素)` |
| | `zip(other)` | 2つを組にする |
| | `take(n)` / `skip(n)` | 先頭 n 個 / n 個飛ばす |
| | `take_while(f)` | 条件を満たす間だけ |
| | `rev()` | 逆順 |
| | `chain(other)` | 連結 |
| | `flat_map(f)` | 変換して平らにする |
| 消費 | `collect()` | Vec / String / HashMap などに集める |
| | `sum()` / `product()` | 合計 / 積 |
| | `count()` | 個数 |
| | `min()` / `max()` | 最小 / 最大（`Option`） |
| | `find(f)` | 最初に条件を満たす要素（`Option`） |
| | `any(f)` / `all(f)` | どれか / すべて |
| | `fold(init, f)` | 畳み込み |

### `&&x` の謎
`v.iter()` は `&i32` を返し、`filter` はさらにその参照 `&&i32` をクロージャに渡します。
パターン `|&&x|` で参照を2回外して `i32` として受け取っています。`|x| **x % 2 == 0` と書いても同じです。

### collect の型指定
`collect` は何に集めるか分からないので、型を書きます。

```rust
let v: Vec<i32> = it.collect();
let v = it.collect::<Vec<_>>();       // ターボフィッシュ構文
let s: String = chars.collect();      // char のイテレータ → String
```

## 3. 自作イテレータ

`Iterator` トレイトの `next` を実装するだけで、上の全メソッドが使えるようになります。

```rust
struct Countdown { n: u32 }

impl Iterator for Countdown {
    type Item = u32;                       // 返す要素の型（関連型）
    fn next(&mut self) -> Option<u32> {
        if self.n == 0 { return None; }    // None で終了
        self.n -= 1;
        Some(self.n + 1)
    }
}

let sum: u32 = Countdown { n: 3 }.sum(); // 3 + 2 + 1 = 6
```

## 4. ループ vs イテレータ
どちらで書いても性能はほぼ同じ（ゼロコスト抽象化）です。
イテレータの方が「何をしたいか」が明確で、インデックスの範囲外アクセスも起きません。

```rust
// ループ版
let mut total = 0;
for x in &v { if *x > 2 { total += x * x; } }
// イテレータ版
let total: i32 = v.iter().filter(|&&x| x > 2).map(|x| x * x).sum();
```

## サンプルを動かす

```sh
cargo run -p ch09_closures_iterators --example 01_closures
cargo run -p ch09_closures_iterators --example 02_iterators
cargo run -p ch09_closures_iterators --example 03_custom_iterator
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（9-1 〜 9-8）。

| 番号 | 内容 |
|---|---|
| 9-1 | クロージャを受け取る関数 |
| 9-2 | クロージャを返す関数（`move`） |
| 9-3 | 状態を持つクロージャ（`FnMut`） |
| 9-4 | `filter` + `map` + `collect` |
| 9-5 | `zip` + `sum` |
| 9-6 | 文字列のイテレータ処理 |
| 9-7 | `find` と `Option` |
| 9-8 | 自作イテレータ `Fibonacci`（チャレンジ） |

```sh
../scripts/check.sh 9             # 自分の解答をテスト
../scripts/check.sh 9 --solution  # 模範解答をテスト
```

模範解答: `solutions/exercises.rs`

## 確認クイズ
1. `v.iter().map(|x| x * 2);` だけ書いて実行しても何も起きないのはなぜ？
2. `let mut c = 0; let inc = || c += 1;` で `inc()` を呼ぶとエラーになる。どう直す？
3. `iter()` と `into_iter()` の違いは？
4. 関数から `|x| x + n` を返すとき `move` が必要な理由は？

<details><summary>答え</summary>

1. イテレータは怠惰で、`collect` や `sum` などで消費しないと実行されないため（コンパイラも警告を出す）
2. `inc` は c を書き換えるので `FnMut`。`let mut inc = || c += 1;` と `mut` を付ける
3. `iter()` は要素への参照 `&T` を返し元のコレクションは残る。`into_iter()` は要素そのもの `T` を返しコレクションを消費する
4. n は関数のローカル変数で、関数を抜けると破棄される。参照のままだとダングリングになるので、`move` で所有権（コピー）をクロージャに移す
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第13章 "Functional Language Features: Iterators and Closures"
- `rustup doc --std` → `std::iter::Iterator`（使えるメソッドの一覧。ぜひ眺めてみよう）
