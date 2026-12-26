# Rust ゼロからコース（オフライン対応）

Rust を **まったくの初心者から** 段階的に学ぶための教材です。
外部クレートに一切依存しないため、**一度クローンすればネット接続なしで最後まで学習できます**。

## 学び方（1章あたりの流れ）

1. `chNN_xxx/README.md` を読む（解説・コード例）
2. サンプルを動かす: `cargo run -p chNN_xxx --example <名前>`
3. `chNN_xxx/src/exercises.rs` の `todo!()` を埋める
4. テストで答え合わせ: `./scripts/check.sh N`
5. 詰まったら `chNN_xxx/solutions/exercises.rs` を見る
6. README 末尾の確認クイズに答える → [PROGRESS.md](PROGRESS.md) にチェック

## ロードマップ

| 章 | テーマ | 主なキーワード |
|---|---|---|
| [01](ch01_hello/README.md) | Hello, Rust! | cargo, println!, format! |
| [02](ch02_basics/README.md) | 基本文法 | 変数, 可変性, 型, 関数, if/loop/while/for |
| [03](ch03_ownership/README.md) | 所有権 ★最重要 | ムーブ, 借用, 参照, スライス |
| [04](ch04_structs/README.md) | 構造体 | struct, impl, メソッド, 関連関数 |
| [05](ch05_enums/README.md) | 列挙型とパターン | enum, match, Option, if let |
| [06](ch06_collections/README.md) | コレクション | Vec, String, HashMap |
| [07](ch07_errors/README.md) | エラー処理 | panic!, Result, ? 演算子 |
| [08](ch08_generics_traits/README.md) | ジェネリクスとトレイト | <T>, trait, ライフタイム |
| [09](ch09_closures_iterators/README.md) | クロージャとイテレータ | \|x\|, map/filter/fold |
| [10](ch10_modules_testing/README.md) | モジュールとテスト | mod, pub, use, #[test] |
| [11](ch11_smart_pointers/README.md) | スマートポインタ | Box, Rc, RefCell |
| [12](ch12_concurrency/README.md) | 並行処理 | thread, channel, Arc<Mutex> |
| [13](ch13_project/README.md) | 総合プロジェクト | CLI ツールを作る |

目安: 1章 1〜3時間。第3章（所有権）は Rust 最大の山場なので時間をかけてOK。

## コマンド早見表

```sh
cd rust_course

./scripts/check.sh 3              # 第3章の自分の解答をテスト
./scripts/check.sh 3 --solution   # 第3章の模範解答をテスト
./scripts/check.sh all            # 全章の進捗を一覧表示

cargo run -p ch03_ownership --example 01_move   # サンプル実行
cargo test -p ch03_ownership ex3_2              # 特定の演習だけテスト
```

## ディレクトリ構成

```
rust_course/
├── README.md            ← いまここ
├── PROGRESS.md          ← 進捗チェックリスト
├── docs/
│   ├── offline.md       ← オフライン環境の準備・公式ドキュメントの見方
│   └── cheatsheet.md    ← 文法チートシート
├── scripts/check.sh     ← テスト実行スクリプト
├── .cargo/config.toml   ← offline = true（ネットに繋がない設定）
└── chNN_xxx/            ← 各章（すべて同じ構成）
    ├── README.md        ← 教科書本文
    ├── examples/        ← 動かして学ぶサンプル
    ├── src/exercises.rs ← ★ あなたが書く演習
    ├── solutions/       ← 模範解答
    └── tests/           ← 採点用テスト
```

## 自由に試すには
各章の `examples/` に新しいファイル（例: `examples/my_test.rs`、`fn main()` 付き）を作れば
`cargo run -p chNN_xxx --example my_test` でそのまま実行できます。

## 次のステップ
- オフラインで読める公式書籍: [docs/offline.md](docs/offline.md)
- 演習をすべて解き直したいとき: `git checkout -- chNN_xxx/src/exercises.rs`
