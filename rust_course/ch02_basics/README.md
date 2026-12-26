# 第2章 変数・データ型・関数・制御フロー

## この章のゴール
- `let` / `let mut` / `const` の違いがわかる
- 主要なデータ型（整数・浮動小数点・bool・char・タプル・配列）を使える
- 関数を定義し、「式」と「文」の違いを理解する
- `if` / `loop` / `while` / `for` で処理の流れを制御できる

---

## 1. 変数と可変性

```rust
let x = 5;      // 不変（イミュータブル）。あとから変更できない
let mut y = 5;  // mut を付けると変更できる
y = 6;
```

Rust の変数は **デフォルトで不変** です。「変わらないこと」を前提にするとバグが減るため、変更したいときだけ `mut` を明示します。

```rust
let x = 5;
x = 6; // エラー: cannot assign twice to immutable variable `x`
```

### 定数 `const`
```rust
const MAX_POINTS: u32 = 100_000;
```
- 型注釈が **必須**
- `mut` は付けられない（常に不変）
- 名前は大文字スネークケース（`MAX_POINTS`）
- 数値の `_` は読みやすさのための区切り（`100_000` = 100000）

### シャドーイング
```rust
let x = 5;
let x = x + 1;          // 新しい x を作る（古い x は隠れる）
let x = x.to_string();  // 型を変えてもOK
```
`mut` との違い: シャドーイングは **新しい変数を作る** ので型を変えられます。

---

## 2. データ型

Rust は **静的型付け** 言語です。多くの場合、型は推論されますが、必要なら `: 型` で注釈します。

### スカラー型（1つの値）

| 種類 | 型 | 例 |
|---|---|---|
| 符号あり整数 | `i8` `i16` `i32` `i64` `i128` `isize` | `-42` |
| 符号なし整数 | `u8` `u16` `u32` `u64` `u128` `usize` | `255` |
| 浮動小数点 | `f32` `f64` | `3.14` |
| 真偽値 | `bool` | `true` / `false` |
| 文字 | `char` | `'a'`, `'あ'`, `'🦀'` |

- 整数のデフォルトは `i32`、浮動小数点のデフォルトは `f64`
- `usize` は配列の添字・長さに使う型
- `char` はシングルクォート `'`、文字列はダブルクォート `"`

#### 整数オーバーフロー
デバッグビルドではオーバーフローすると **panic**（プログラム停止）します。意図的に扱うには:

```rust
let b: u8 = 255;
b.checked_add(1);     // None（失敗を Option で返す）
b.wrapping_add(1);    // 0（一周する）
b.saturating_add(1);  // 255（上限で止まる）
```

#### 型変換は `as` で明示
```rust
let n: i32 = 7;
let f = n as f64 / 2.0;  // 3.5
```
Rust は **暗黙の型変換をしません**。`i32 + f64` はエラーになります。

### 複合型

```rust
// タプル: 異なる型をまとめる（長さ固定）
let tup: (i32, f64, char) = (500, 6.4, 'z');
let (x, y, z) = tup;   // 分解
let first = tup.0;     // 添字でアクセス

// 配列: 同じ型・長さ固定
let a = [1, 2, 3, 4, 5];
let zeros = [0; 3];    // [0, 0, 0]
let first = a[0];
let len = a.len();
```

範囲外アクセス（`a[10]`）は実行時に panic します。C のように不正なメモリを読むことはありません。

> 長さが変わるリストは `Vec`（第6章）を使います。

---

## 3. 関数

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- 名前はスネークケース（`add_numbers`）
- 引数には **必ず型** を書く
- 戻り値の型は `-> 型`。戻り値がなければ省略（実際には `()` = ユニット型を返す）

### 文（statement）と式（expression）
Rust で一番大事な考え方のひとつです。

- **式**: 値を返す（`5`, `a + b`, `if ...`, `{ ... }` ブロック）
- **文**: 値を返さない（`let x = 5;`、末尾に `;` を付けた式）

```rust
fn five() -> i32 {
    5          // 式 → 5 を返す
}

fn broken() -> i32 {
    5;         // 文 → () を返すのでエラー！
}
```

ブロック `{}` も式です:
```rust
let y = {
    let x = 3;
    x + 1      // ブロックの値は 4
};
```

途中で抜けたいときは `return` を使います:
```rust
fn abs(x: i32) -> i32 {
    if x < 0 {
        return -x;
    }
    x
}
```

---

## 4. 制御フロー

### `if`
```rust
if n < 0 {
    println!("負");
} else if n == 0 {
    println!("ゼロ");
} else {
    println!("正");
}
```
- 条件は **必ず `bool`**。`if 1 { }` はエラー（C や JS と違う）
- `if` は式なので値を返せる:

```rust
let kind = if n % 2 == 0 { "偶数" } else { "奇数" };
```
両方の分岐は **同じ型** でなければなりません。

### `loop`（無限ループ）
```rust
let mut count = 0;
let result = loop {
    count += 1;
    if count == 10 {
        break count * 2;  // break で値を返せる
    }
};
```

ネストしたループはラベルで抜けられます:
```rust
'outer: for i in 0..3 {
    for j in 0..3 {
        if i + j == 3 { break 'outer; }
    }
}
```

### `while`
```rust
let mut n = 3;
while n > 0 {
    println!("{n}");
    n -= 1;
}
```

### `for`（最もよく使う）
```rust
for i in 1..4 { }        // 1, 2, 3（終端を含まない）
for i in 1..=4 { }       // 1, 2, 3, 4（終端を含む）
for i in (1..4).rev() { } // 3, 2, 1

let arr = [10, 20, 30];
for x in arr { }                          // 要素を順に
for (i, x) in arr.iter().enumerate() { }  // 添字つき
```

> `for` は範囲外アクセスの心配がなく速いので、`while` で添字を回すより推奨されます。

---

## サンプルを動かす

```sh
cargo run -p ch02_basics --example 01_variables
cargo run -p ch02_basics --example 02_types
cargo run -p ch02_basics --example 03_control_flow
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（全8問）。

| 番号 | 内容 | 使う知識 |
|---|---|---|
| 2-1 | 摂氏→華氏 | 浮動小数点 |
| 2-2 | 偶数判定 | `%`, `bool` |
| 2-3 | 3つの最大値 | `if` 式 |
| 2-4 | 成績評価 | `else if`, `char` |
| 2-5 | 1〜n の合計 | `for`, `mut` |
| 2-6 | 階乗 | ループ |
| 2-7 | FizzBuzz | 条件分岐, `String` |
| 2-8 | フィボナッチ（発展） | ループ or 再帰 |

```sh
../scripts/check.sh 2             # 自分の解答をテスト
../scripts/check.sh 2 --solution  # 模範解答をテスト
cargo test -p ch02_basics ex2_5   # 特定の演習だけテスト
```

模範解答: `solutions/exercises.rs`

## 確認クイズ
1. `let mut x = 5;` と、`let x = 5; let x = 6;`（シャドーイング）の違いは？
2. `let a: i32 = 10; let b: f64 = 2.5; a * b` はコンパイルできる？
3. 次のコードの `y` の値は？
   ```rust
   let y = { let x = 2; x * x };
   ```
4. `for i in 0..5` で `i` が取る値は？
5. 次のコードはなぜエラー？
   ```rust
   let n = if true { 1 } else { "one" };
   ```

<details><summary>答え</summary>

1. `mut` は同じ変数の値を変える（型は変えられない）。シャドーイングは新しい変数を作るので型も変えられる
2. できない。暗黙の型変換がないので `a as f64 * b` と書く
3. `4`（ブロックの最後の式が値になる）
4. 0, 1, 2, 3, 4（5 は含まない）
5. `if` の両方の分岐の型が違う（`i32` と `&str`）
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第3章 "Common Programming Concepts"
- `rustup doc --std` → プリミティブ型 `i32`, `f64`, `char` のページ（`checked_add` などのメソッド一覧）
- `rustup doc --rust-by-example` → "Primitives", "Flow of Control"
