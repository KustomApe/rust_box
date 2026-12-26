# 第7章 エラー処理（panic・Result・? 演算子・独自エラー型）

## この章のゴール
- 回復不能なエラー（`panic!`）と回復可能なエラー（`Result`）を使い分けられる
- `match` / `?` 演算子で `Result` を扱える
- `map_err` や `From` でエラーの型を変換できる
- 独自のエラー型を作り、`Display` で分かりやすく表示できる

Rust には **例外（try/catch）がありません**。エラーは「戻り値」として型で表現され、
処理し忘れるとコンパイラが警告してくれます。

## 1. panic! ― 回復不能なエラー
プログラムのバグなど「続行してはいけない」状況では `panic!` でプログラムを停止します。

```rust
panic!("想定外の状態です");
let v = vec![1, 2, 3];
v[99];                 // 範囲外アクセス → panic
"abc".parse::<i32>().unwrap(); // Err を unwrap → panic
```

`RUST_BACKTRACE=1 cargo run` で、どこで panic したかの履歴（バックトレース）が見られます。

**使いどころ**: サンプル・テスト・プロトタイプ、または「論理的に絶対起きない」ケース。
ユーザー入力やファイルなど **失敗しうる外部要因** には `Result` を使います。

## 2. Result<T, E> ― 回復可能なエラー

```rust
enum Result<T, E> {
    Ok(T),   // 成功。T は成功時の値
    Err(E),  // 失敗。E はエラーの値
}
```

```rust
let r: Result<i32, std::num::ParseIntError> = "42".parse::<i32>();
match r {
    Ok(n) => println!("数値: {n}"),
    Err(e) => println!("失敗: {e}"),
}
```

### よく使うメソッド

| メソッド | 意味 |
|---|---|
| `is_ok()` / `is_err()` | 成功か |
| `unwrap()` / `expect("msg")` | 中身を取り出す。Err なら panic |
| `unwrap_or(v)` / `unwrap_or_else(f)` | Err ならデフォルト値 |
| `map(f)` | Ok の中身を変換 |
| `map_err(f)` | Err の中身を変換 |
| `ok()` | `Result<T,E>` → `Option<T>` |
| `option.ok_or(err)` | `Option<T>` → `Result<T,E>` |

## 3. ? 演算子 ― エラーの伝播
`?` は「**Ok なら中身を取り出す、Err ならそのエラーで即 return する**」演算子です。

```rust
fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}
```

これは次の match と同じ意味です:

```rust
let x: i32 = match a.parse() {
    Ok(v) => v,
    Err(e) => return Err(e.into()), // ← into() で型変換もされる
};
```

**注意**
- `?` は **戻り値が `Result`（または `Option`）の関数の中** でしか使えない
- `Option` に対して使うと「None なら return None」になる

```rust
fn first_char(s: &str) -> Option<char> {
    let word = s.split_whitespace().next()?; // None なら return None
    word.chars().next()
}
```

### main で ? を使う

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?;
    println!("{n}");
    Ok(())
}
```

`Box<dyn Error>` は「どんなエラー型でも入る箱」です。小さなプログラムで手軽に使えます。

## 4. エラー型の変換

### map_err で変換

```rust
let n: i64 = s.parse().map_err(|_| AgeError::NotANumber)?;
```

### From トレイトで自動変換
`?` はエラーを返すときに `From::from` を呼びます。`From` を実装しておくと、自動で変換されます。

```rust
impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadValue(e)
    }
}

fn parse(line: &str) -> Result<i32, ConfigError> {
    let v: i32 = line.parse()?;  // ParseIntError → ConfigError に自動変換！
    Ok(v)
}
```

## 5. 独自エラー型
アプリのエラーは enum で定義すると、呼び出し側で種類ごとに処理できます。

```rust
use std::fmt;

#[derive(Debug)]
enum AgeError {
    Empty,
    NotANumber,
    TooOld,
}

// ユーザー向け表示（{} で出力できるようになる / to_string() も使える）
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgeError::Empty => write!(f, "年齢が入力されていません"),
            AgeError::NotANumber => write!(f, "数字で入力してください"),
            AgeError::TooOld => write!(f, "大きすぎます"),
        }
    }
}

// std の Error トレイトも実装すると Box<dyn Error> に入れられる
impl std::error::Error for AgeError {}
```

> 実務では `thiserror` / `anyhow` クレートで定型コードを減らすことが多いですが、
> 仕組みを理解するためにこの章では標準ライブラリだけで書きます。

## 6. 使い分けまとめ

| 状況 | 使うもの |
|---|---|
| 値がない可能性がある | `Option<T>` |
| 失敗の理由を伝えたい | `Result<T, E>` |
| バグ・続行不能 | `panic!` |
| 呼び出し元にエラーを任せる | `?` |
| テスト・試作で手早く | `unwrap()` / `expect()` |

## サンプルを動かす

```sh
cargo run -p ch07_errors --example 01_panic          # 最後に panic します（意図通り）
cargo run -p ch07_errors --example 02_result
cargo run -p ch07_errors --example 03_custom_error
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（8問。7-7, 7-8 はトレイト実装の中の `todo!()` を埋めます）。

```sh
../scripts/check.sh 7             # 自分の解答をテスト
../scripts/check.sh 7 --solution  # 模範解答をテスト（答え合わせ）
```

特定の演習だけ試すには: `cargo test -p ch07_errors ex7_6`

模範解答: `solutions/exercises.rs`（まずは自力で！）

## 確認クイズ
1. 次のコードはなぜコンパイルエラー？
   ```rust
   fn main() {
       let n: i32 = "5".parse()?;
   }
   ```
2. `?` 演算子が Err を受け取ったとき、内部で何が起きる？
3. ユーザーが入力したファイル名のファイルが存在しなかった。`panic!` と `Result` のどちらを使うべき？
4. `Option<T>` を `Result<T, E>` に変換するメソッドは？
5. 独自エラー型に `Display` を実装すると何が嬉しい？

<details><summary>答え</summary>

1. `main` の戻り値が `()` で `Result` ではないため `?` が使えない。`fn main() -> Result<(), Box<dyn std::error::Error>>` にして最後に `Ok(())` を返す
2. `From::from` でエラーを関数の戻り値のエラー型に変換し、`return Err(...)` する
3. `Result`。ユーザー入力は失敗しうる外部要因であり、プログラムのバグではないため、エラーメッセージを出して再入力させるなど回復できる
4. `ok_or(err)`（遅延評価なら `ok_or_else(|| ...)`）
5. `println!("{e}")` や `e.to_string()` でユーザー向けメッセージを表示でき、`std::error::Error` トレイトの実装要件も満たせる
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第9章 "Error Handling"
- `rustup doc std::result::Result` → Result のメソッド一覧
- `rustup doc std::error::Error` / `rustup doc std::fmt::Display`
