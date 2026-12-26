# 第10章 モジュールとテスト

## この章のゴール
- `mod` / `pub` / `use` でコードを整理し、公開範囲を制御できる
- モジュールを複数ファイルに分割できる
- パッケージ・クレート・モジュールの関係がわかる
- ユニットテスト・結合テスト・ドキュメントテストを書いて実行できる

## 1. パッケージ・クレート・モジュール

| 用語 | 意味 | 例 |
|---|---|---|
| **パッケージ** | `Cargo.toml` を持つ単位。1つ以上のクレートを含む | この `ch10_modules_testing/` |
| **クレート** | コンパイルの単位。バイナリ（`main.rs`）かライブラリ（`lib.rs`） | `ch10_modules_testing` ライブラリ |
| **モジュール** | クレート内の名前空間。公開範囲を管理 | `geometry`, `bank` |
| **ワークスペース** | 複数パッケージをまとめたもの | このコース全体（`../Cargo.toml`） |

## 2. モジュールと公開範囲

```rust
mod restaurant {
    pub mod front {
        pub fn add_to_waitlist() { seat(); }  // 公開
        fn seat() {}                          // 非公開（デフォルト）
    }
}

restaurant::front::add_to_waitlist();  // ✅
restaurant::front::seat();             // ❌ private function
```

- **すべてはデフォルトで非公開**。外に見せたいものだけ `pub` を付ける
- 子モジュールは親の非公開要素を使える（逆は不可）

### 構造体と列挙型の公開

```rust
pub struct Account {
    pub owner: String,  // 公開フィールド
    balance: u64,       // 非公開フィールド → 外から直接書き換え不可
}
pub enum Drink { Coffee, Tea }  // enum は pub にすれば全バリアント公開
```

非公開フィールドがあると外部から `Account { .. }` で作れないので、`new()` などのコンストラクタを用意します。
これが **カプセル化**（残高を勝手にマイナスにさせない等）です。

### パスの書き方

| 書き方 | 意味 |
|---|---|
| `crate::a::b` | クレートのルートからの絶対パス |
| `self::a` | 現在のモジュールから |
| `super::a` | 親モジュールから（`../` のようなもの） |

### use

```rust
use std::collections::HashMap;          // 型は最後まで書くのが慣習
use std::io::{self, Read, Write};       // まとめて
use std::fmt::Result as FmtResult;      // 別名
use crate::geometry::shapes::*;         // 全部（多用は非推奨）
pub use geometry::shapes::Square;       // 再公開（利用者に短いパスを提供）
```

> 💡 関数は親モジュールまでを `use` して `front::add_to_waitlist()` と呼ぶのが慣習です（どこの関数か分かりやすいため）。

## 3. ファイル分割

モジュールの中身は別ファイルに書けます。

```
src/
├── lib.rs          // mod geometry;  と書くと…
├── geometry.rs     // ← ここが読み込まれる（geometry モジュール）
└── geometry/
    └── shapes.rs   // geometry.rs の中の pub mod shapes; で読み込まれる
```

- `mod 名前;`（セミコロンで終わる）→ `名前.rs` または `名前/mod.rs` を読み込む
- 読み込まれたファイルには `mod 名前 { }` の **中身だけ** を書く
- `use` はファイルを読み込まない（パスを短くするだけ）。読み込むのは `mod`

`examples/03_file_modules/` が実際に動く例です。

## 4. テスト

### 4-1. ユニットテスト（同じファイル内）

```rust
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]          // cargo test のときだけコンパイル
mod tests {
    use super::*;     // テスト対象を取り込む

    #[test]
    fn it_adds() {
        assert_eq!(add(2, 3), 5);
    }
}
```

- 同じクレート内なので **非公開関数もテストできる**

### アサーションマクロ

| マクロ | 用途 |
|---|---|
| `assert!(条件)` | 条件が true |
| `assert_eq!(左, 右)` | 等しい（失敗時に両方の値を表示） |
| `assert_ne!(左, 右)` | 等しくない |
| `assert!(cond, "メッセージ {}", x)` | 失敗時のメッセージ付き |

### 特殊なテスト

```rust
#[test]
#[should_panic(expected = "ゼロ除算")]   // panic すれば成功
fn divide_by_zero() { divide(1, 0); }

#[test]
fn with_result() -> Result<(), String> { // ? が使える
    account.withdraw(10)?;
    Ok(())
}

#[test]
#[ignore]                                 // 普段はスキップ
fn slow() { }
```

### 4-2. 結合テスト（`tests/` ディレクトリ）

`tests/*.rs` は **外部の利用者** としてクレートを使うテストです。`pub` なものしか触れません。
この章の `tests/exercises.rs` がそれです。

```rust
// tests/exercises.rs
use ch10_modules_testing::bank::Account;

#[test]
fn deposit() { ... }
```

### 4-3. ドキュメントテスト

`///` のコメント内のコードブロックは **実行されるサンプル** になります。ドキュメントとコードがずれるのを防げます。

````rust
/// うるう年判定
///
/// ```
/// assert!(my_crate::is_leap_year(2024));
/// ```
pub fn is_leap_year(year: u32) -> bool { ... }
````

`cargo doc --open` で生成したドキュメントにもそのまま載ります。

### テストの実行方法

```sh
cargo test                       # 全テスト
cargo test fizzbuzz              # 名前に "fizzbuzz" を含むテストだけ
cargo test --test exercises      # tests/exercises.rs だけ
cargo test --doc                 # ドキュメントテストだけ
cargo test -- --nocapture        # テスト中の println! を表示
cargo test -- --ignored          # #[ignore] のテストを実行
cargo test -- --test-threads=1   # 並列実行しない
```

## サンプルを動かす

```sh
cargo run  -p ch10_modules_testing --example 01_modules
cargo run  -p ch10_modules_testing --example 02_testing
cargo test -p ch10_modules_testing --example 02_testing   # 例の中のテストを実行
cargo run  -p ch10_modules_testing --example 03_file_modules
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（10-1 〜 10-6）。
この章では **ユニットテスト（exercises.rs 内）・結合テスト（tests/）・ドキュメントテスト** の3種類すべてが実行されます。

| 番号 | 内容 |
|---|---|
| 10-1 | 入れ子モジュール内のメソッド |
| 10-2 | `self::` / `super::` でモジュール間の関数を呼ぶ |
| 10-3 | 非公開フィールドとカプセル化（銀行口座） |
| 10-4 | ドキュメントテスト付きの関数 |
| 10-5 | `#[should_panic]` で検証される panic |
| 10-6 | FizzBuzz ＋ **自分でユニットテストを追加** |

```sh
../scripts/check.sh 10             # 自分の解答をテスト
../scripts/check.sh 10 --solution  # 模範解答をテスト
cargo test -p ch10_modules_testing --doc   # ドキュメントテストだけ
```

模範解答: `solutions/exercises.rs`

> 📝 このコースの各章の `src/lib.rs` も、`mod` と `#[path]` と `pub use` で「演習」と「模範解答」を切り替えるモジュールの実例です。読んでみましょう。

## 確認クイズ
1. `pub struct User { name: String }` を別モジュールから `User { name: ... }` で作れないのはなぜ？
2. `use` と `mod` の違いは？
3. `tests/` 内の結合テストから非公開関数を呼べないのはなぜ？
4. `#[cfg(test)]` を付ける理由は？
5. 子モジュール内から親モジュールの関数 `log` を呼ぶには？

<details><summary>答え</summary>

1. 構造体が pub でもフィールド `name` は非公開のまま。`pub name` にするか、`pub fn new()` を用意する
2. `mod` はモジュールを宣言（ファイルの読み込み）する。`use` は既にあるモジュールへのパスを短縮するだけ
3. 結合テストは別のクレートとしてコンパイルされ、外部の利用者と同じ立場だから
4. テスト用のコードを通常ビルドに含めないため（バイナリサイズ・コンパイル時間の削減）
5. `super::log()`（または `crate::...` の絶対パス）
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第7章 "Managing Growing Projects with Packages, Crates, and Modules"、第11章 "Writing Automated Tests"
- `rustup doc --cargo` → "Cargo Targets"（tests/ や examples/ の扱い）
