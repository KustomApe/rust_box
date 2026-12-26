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

| パス | 内容 |
|---|---|
| `README.md` | 学び方の手順、章ごとのロードマップ、コマンド早見表 |
| `PROGRESS.md` | 章ごとの進捗チェック表と、つまずいた点を書くメモ欄 |
| `docs/offline.md` | `rustup doc` で公式ドキュメントをオフラインで読む方法、`cargo vendor` の使い方 |
| `docs/cheatsheet.md` | 文法の早見表と、よく出るエラー番号の一覧 |
| `scripts/check.sh` | 採点スクリプト（`2`、`2 --solution`、`all` を指定して使う） |
| `.cargo/config.toml` | `offline = true`（ネットに繋がない設定） |
| `Cargo.toml` | ワークスペース設定。`ch*` を自動で含める |

## 各章の内容

各章には `README.md`（解説と確認クイズ）、`examples/`、`src/exercises.rs`（自分で書く演習）、`solutions/`（模範解答）、`tests/`（採点用テスト）が入っています。

| 章 | サンプル（examples） | 演習 |
|---|---|---|
| **01 hello** | `01_hello`、`02_format` | `greeting`、`greet`、`add` |
| **02 basics** | `01_variables`、`02_types`、`03_control_flow` | 温度変換、偶数判定、3つの最大値、成績評価、合計、階乗、FizzBuzz、フィボナッチ |
| **03 ownership** | `01_move_clone`、`02_borrowing`、`03_slices` | `byte_len`、`add_exclamation`、`shout`、`sum`、`double_all`、`first_word`、`longest_word`、`split_half`（引数の型が `String`、`&`、`&mut`、スライスと問題ごとに変わる） |
| **04 structs** | `01_define_struct`、`02_methods` | `Rectangle`、`Point`、`Counter`、`BankAccount`、`Color` に `impl` を書く |
| **05 enums** | `01_enum_match`、`02_option`、`03_while_let` | `Direction`、`Shape`、`Message` を使った match、`safe_div`、`first_even`、`add_options`、`collect_writes` |
| **06 collections** | `01_vec`、`02_string`、`03_hashmap` | `sum_evens`、`squares`、`remove_duplicates`、`reverse_words`、`capitalize`、`word_count`、`group_by_length`、`most_frequent_char` |
| **07 errors** | `01_panic`、`02_result`、`03_custom_error` | `parse_number`、`add_strings`（`?` を使う）、`divide`、`parse_all`、`initial`、独自のエラー型 `AgeError` と `ConfigError` |
| **08 generics_traits** | `01_generics`、`02_traits`、`03_lifetimes` | `largest<T>`、`Pair<T>`、`Shape` トレイト（`Circle`、`Rect`）、`Display` の実装、`longest<'a>`、`Stack<T>` |
| **09 closures_iterators** | `01_closures`、`02_iterators`、`03_custom_iterator` | `apply_twice`、`make_adder`、`make_counter`、`squares_of_evens`、`dot_product`、`capitalize_words`、`first_long_word`、自作の `Fibonacci` イテレータ |
| **10 modules_testing** | `01_modules`、`02_testing`、`03_file_modules/`（ファイル分割の例） | `geometry` モジュール、`bank` モジュール（非公開フィールド）、`is_leap_year`（ドキュメントテスト付き）、`divide`（`should_panic` で確認）、`fizzbuzz`（テストも自分で書く） |
| **11 smart_pointers** | `01_box_and_list`、`02_rc_refcell`、`03_drop_deref` | `boxed_sum`、`Box` で作る連結リスト `List`、二分探索木 `Tree`、`Rc` で共有する `make_shared`、`increment_all`、`MyBox`（Deref）、`DropLogger`（Drop） |
| **12 concurrency** | `01_threads`、`02_channel`、`03_arc_mutex` | `squares_in_threads`、`parallel_sum`、`collect_messages`、`concurrent_counter`、`max_per_chunk`（scoped thread）、`pipeline` |
| **13 project** | `01_args_and_files`、`02_library_demo` | grep 風の検索ツールと ToDo 管理の CLI。README の Step1〜5 に沿って `parse_args`、`search`、`stats`、`word_frequencies`、`TodoList`、`run` を実装する。`src/main.rs` は完成済みで、試し用の `poem.txt` と `todo.txt`、採点しない発展課題が6つ付いています |

サンプルは `cargo run -p <章名> --example <名前>` で実行できます（例: `cargo run -p ch05_enums --example 02_option`）。

## 自由に試すには
各章の `examples/` に新しいファイル（例: `examples/my_test.rs`、`fn main()` 付き）を作れば
`cargo run -p chNN_xxx --example my_test` でそのまま実行できます。

## 次のステップ
- オフラインで読める公式書籍: [docs/offline.md](docs/offline.md)
- 演習をすべて解き直したいとき: `git checkout -- chNN_xxx/src/exercises.rs`
