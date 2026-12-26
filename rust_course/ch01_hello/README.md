# 第1章 Hello, Rust!

## この章のゴール
- Rust のプログラムを書いて実行できる
- `cargo` の基本コマンドがわかる
- `println!` / `format!` で文字列を出力・組み立てできる

## 1. Rust とは
Rust は **速さ（C/C++並み）** と **安全性（メモリ安全・データ競合なし）** を両立する言語です。
ガベージコレクタを持たず、代わりに **所有権（第3章）** という仕組みでメモリを管理します。
コンパイラが厳しい分、「コンパイルが通れば大半のバグは潰れている」状態を目指せます。

## 2. 最小のプログラム

```rust
fn main() {
    println!("Hello, Rust!");
}
```

- `fn main()` … プログラムの入口（エントリポイント）
- `println!` … 末尾に `!` が付くのは **マクロ**。関数とは別物だが、今は「便利な命令」と思えばOK
- 文の終わりは `;`

`rustc` で直接コンパイルもできます:

```sh
rustc hello.rs && ./hello
```

## 3. Cargo（カーゴ）
実際の開発では **Cargo**（ビルドツール兼パッケージマネージャ）を使います。

| コマンド | 意味 |
|---|---|
| `cargo new myapp` | 新しいプロジェクトを作る |
| `cargo build` | ビルド（`target/debug/` に出力） |
| `cargo run` | ビルドして実行 |
| `cargo check` | コンパイルが通るかだけ確認（速い） |
| `cargo test` | テストを実行 |
| `cargo build --release` | 最適化ビルド |
| `cargo fmt` | コード整形 |
| `cargo clippy` | Lint（より良い書き方を提案） |
| `cargo doc --open` | ドキュメント生成・表示 |

プロジェクト構成:

```
myapp/
├── Cargo.toml   # パッケージ情報・依存関係
└── src/
    └── main.rs  # ソースコード
```

## 4. フォーマット出力

```rust
let name = "Ferris";
println!("こんにちは、{}さん", name);  // 位置で埋め込み
println!("こんにちは、{name}さん");     // 変数名で埋め込み
println!("{:?}", [1, 2, 3]);           // デバッグ表示
println!("{:.2}", 3.14159);            // 小数2桁 → 3.14
let s = format!("{} + {} = {}", 1, 2, 3); // String を作る
```

## 5. 関数の基本（さわりだけ）

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b   // ← セミコロンなしの「最後の式」が戻り値
}
```

- 引数には必ず型を書く
- `-> 型` で戻り値の型
- 詳しくは第2章で

## サンプルを動かす

```sh
cargo run -p ch01_hello --example 01_hello
cargo run -p ch01_hello --example 02_format
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください。

```sh
../scripts/check.sh 1             # 自分の解答をテスト
../scripts/check.sh 1 --solution  # 模範解答をテスト（答え合わせ）
```

模範解答: `solutions/exercises.rs`（まずは自力で！）

## 確認クイズ
1. `println!` の `!` は何を表す？
2. `cargo check` と `cargo build` の違いは？
3. 次の関数がコンパイルエラーになる理由は？
   ```rust
   fn two() -> i32 {
       2;
   }
   ```

<details><summary>答え</summary>

1. マクロであること
2. `check` は型チェックのみで実行ファイルを作らないので速い
3. `2;` はセミコロンで「文」になり値を返さない（`()` を返す）。`2` と書く
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第1章 "Getting Started"
- `rustup doc --std` → `std::fmt`（フォーマットの詳細）
