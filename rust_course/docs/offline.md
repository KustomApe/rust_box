# オフライン学習ガイド

## 1. この教材がオフラインで動く理由
- 外部クレート（crates.io）に依存していない → ダウンロード不要
- `.cargo/config.toml` に `offline = true` を設定 → cargo がネットを見に行かない

一度 `cargo build` しておけば、以後はネットなしで全部動きます。

```sh
cd rust_course
cargo build --workspace --all-targets   # 出かける前に一回やっておくと安心
```

## 2. Rust 公式ドキュメントをオフラインで読む
rustup でインストールした Rust には公式ドキュメント一式が同梱されています。

| コマンド | 内容 |
|---|---|
| `rustup doc --book` | **The Rust Programming Language**（通称 "the book"、本教材の元ネタ） |
| `rustup doc --rust-by-example` | Rust by Example（例で学ぶ） |
| `rustup doc --std` | 標準ライブラリ API リファレンス |
| `rustup doc --reference` | 言語リファレンス |
| `rustup doc --cargo` | Cargo の本 |
| `rustup doc std::vec::Vec` | 特定の型のページを直接開く |
| `rustc --explain E0382` | コンパイルエラー番号の詳しい解説（ターミナルで読める！） |

ドキュメントが入っていない場合（ネットがあるときに一度だけ）:

```sh
rustup component add rust-docs
```

> 補足: Homebrew 版の rustc が PATH で優先されている場合も、`rustup doc` は rustup 側のドキュメントを開きます。

## 3. 自分で書いたコードのドキュメント
```sh
cargo doc -p ch04_structs --open
```
`///` で書いたコメントが HTML になります。

## 4. 外部クレートを使いたくなったら（応用）
ネットがあるうちに依存関係をローカルに保存できます:

```sh
cargo new myapp && cd myapp
cargo add rand            # 依存を追加
cargo vendor              # vendor/ にソースを丸ごと保存
```

表示される設定を `.cargo/config.toml` に貼れば、以後はオフラインでビルドできます。

## 5. エディタ
- VS Code + **rust-analyzer** 拡張（補完・型表示・エラー表示）
- RustRover / IntelliJ + Rust プラグイン
どちらもインストール後はオフラインで動作します。
