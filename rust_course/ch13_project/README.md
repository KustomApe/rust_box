# 第13章 総合プロジェクト: テキスト & ToDo CLI ツール

## この章のゴール
これまでの章で学んだことを総動員して、**std だけで動く実用的な CLI ツール** を作ります。

```sh
$ ch13_project stats poem.txt
lines: 6, words: 48, chars: 327

$ ch13_project search rust poem.txt -i
Rust is a language empowering everyone
...

$ ch13_project todo add todo.txt 牛乳を買う
追加しました: 牛乳を買う
```

| 使う知識 | 章 |
|---|---|
| `enum` とパターンマッチ（スライスパターン） | 第5章 |
| `String` / `Vec` / `HashMap` | 第6章 |
| `Result`、`?`、`Box<dyn Error>` | 第7章 |
| ライフタイム `'a` | 第8章 |
| イテレータ（`filter` / `map` / `collect`） | 第9章 |
| lib と bin の分離、テスト | 第10章 |

## プロジェクト構成
```
ch13_project/
├── Cargo.toml
├── poem.txt              # 動作確認用のテキスト
├── todo.txt              # 動作確認用の ToDo
├── src/
│   ├── main.rs           # CLI の入口（引数 → lib を呼ぶ → 表示）※完成済み
│   ├── lib.rs            # ライブラリの入口（演習/解答の切り替え、USAGE）
│   └── exercises.rs      # ★ ここを実装する
├── solutions/exercises.rs
├── tests/exercises.rs    # 結合テスト
└── examples/
```

### なぜ main.rs と lib に分けるのか
`main.rs` に全部書くと、テストしにくく再利用もできません。Rust の CLI では
**「main は薄く、ロジックは lib に」** が定石です。

- `main.rs` … 引数を集める、`parse_args` → `run` を呼ぶ、結果を表示 / エラーなら `process::exit`
- lib … 純粋な関数（入力 → 出力）。テストから直接呼べる

`run` も「画面に出力」ではなく「出力する文字列を返す」形にしているので、テストで中身を検証できます。

---

## Step 1: 引数を解析する（演習13-1 `parse_args`）
コマンドを `enum` で表現します。文字列のまま扱うより、**型で「ありうる状態」を限定** できます。

```rust
pub enum Command {
    Count { path: String },
    Stats { path: String },
    Search { query: String, path: String, ignore_case: bool },
    TodoList { path: String },
    TodoAdd { path: String, text: String },
    TodoDone { path: String, id: usize },
}
```

引数の解析には **スライスパターン** が便利です:
```rust
let v: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
match v.as_slice() {
    ["count", path] => Ok(Command::Count { path: path.to_string() }),
    ["search", q, path, "-i" | "--ignore-case"] => /* ... */,
    ["todo", "add", path, text @ ..] => /* text は &[&str]。text.join(" ") */,
    _ => Err("...".to_string()),
}
```
- `"-i" | "--ignore-case"` … どちらかに一致（or パターン）
- `text @ ..` … 残り全部をスライスとして束縛
- `if 条件` … マッチガード（例: `if !text.is_empty()`）
- 数値への変換は `id.parse::<usize>()`。失敗は `map_err` でメッセージに変換して `?`

## Step 2: 検索する（演習13-2, 13-3 `search` / `search_case_insensitive`）
```rust
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>
```
戻り値の `&str` は **`contents` の一部** を指しています。`'a` は
「戻り値は `contents` と同じだけ生きる（`query` とは無関係）」とコンパイラに伝える注釈です。

イテレータで書くと 1 行です:
```rust
contents.lines().filter(|line| line.contains(query)).collect()
```
大文字小文字を無視する版は、`query` と各行の両方を `to_lowercase()` して比較します。
（返すのは **元の行** であることに注意）

## Step 3: テキスト統計（演習13-4, 13-5 `stats` / `word_frequencies`）
- 行数: `contents.lines().count()`
- 単語数: `contents.split_whitespace().count()`
- 文字数: `contents.chars().count()`（`len()` はバイト数！日本語は 1 文字 3 バイト）

単語の頻度は `HashMap` の定番パターン:
```rust
let mut counts = HashMap::new();
for word in contents.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
    *counts.entry(word.to_lowercase()).or_insert(0) += 1;
}
```
`HashMap` は順序を持たないので、`Vec` に変換してからソートします:
```rust
let mut list: Vec<(String, usize)> = counts.into_iter().collect();
list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))); // 回数降順 → 単語昇順
list.truncate(top);
```

## Step 4: ToDo 管理（演習13-6 `TodoList`）
ファイル形式はシンプルなテキストです:
```text
[ ] 牛乳を買う
[x] Rust の本を読む
```
- `parse`: 各行を `strip_prefix("[ ] ")` / `strip_prefix("[x] ")` で判定。どちらでもなければ `Err`
  - 行番号が必要なので `lines().enumerate()`
- `to_text`: `parse` の逆。`parse(to_text(x)) == x` になるように作る（往復テストが書ける）
- `complete(id)`: id は **1 始まり**（人間向け）、`Vec` の添字は 0 始まり。`id - 1` は `id == 0` で
  オーバーフローするので `checked_sub(1)` や事前チェックで守る
- `get_mut(i)` は範囲外で `None` を返す（`items[i]` は panic）

## Step 5: 実行する（演習13-7 `run`）
```rust
pub fn run(command: Command) -> Result<String, Box<dyn Error>> {
    let output = match command {
        Command::Stats { path } => {
            let s = stats(&fs::read_to_string(path)?);
            format!("lines: {}, words: {}, chars: {}", s.lines, s.words, s.chars)
        }
        // ...
    };
    Ok(output)
}
```
- `Box<dyn Error>` は「どんなエラーでも入る箱」。`io::Error` も `String` も `?` で自動変換される
- `TodoAdd` はファイルがないとき空リストから始める（`Path::new(path).exists()`）
- 変更したら `fs::write(path, list.to_text())?` で保存

---

## 動かしてみる
```sh
# テスト
../scripts/check.sh 13
../scripts/check.sh 13 --solution

# CLI（rust_course ディレクトリで実行）
cargo run -p ch13_project -- stats ch13_project/poem.txt
cargo run -p ch13_project -- count ch13_project/poem.txt
cargo run -p ch13_project -- search compiler ch13_project/poem.txt
cargo run -p ch13_project -- search RUST ch13_project/poem.txt -i
cargo run -p ch13_project -- todo list ch13_project/todo.txt
cargo run -p ch13_project -- todo add /tmp/my_todo.txt 牛乳を買う
cargo run -p ch13_project -- todo done /tmp/my_todo.txt 1

# 模範解答で動かしたいとき
cargo run -p ch13_project --features solution -- stats ch13_project/poem.txt

# リリースビルドして単体のコマンドとして使う
cargo build -p ch13_project --release
./target/release/ch13_project stats ch13_project/poem.txt
```
`--` より後ろの引数がプログラムに渡されます（前は cargo への引数）。

## サンプルを動かす
```sh
cargo run -p ch13_project --example 01_args_and_files -- ch13_project/poem.txt
cargo run -p ch13_project --example 02_library_demo --features solution
```

## 演習まとめ
| 番号 | Step | 内容 |
|---|---|---|
| 13-1 | 1 | `parse_args`: 引数 → `Command` |
| 13-2 | 2 | `search` |
| 13-3 | 2 | `search_case_insensitive` |
| 13-4 | 3 | `stats` |
| 13-5 | 3 | `word_frequencies` |
| 13-6 | 4 | `TodoList::{parse, to_text, add, complete, render}` |
| 13-7 | 5 | `run` |

模範解答: `solutions/exercises.rs`（まずは自力で！）

## 発展課題（テストなし・自由に）
1. `todo remove <file> <id>` を追加する（`Vec::remove`）
2. 環境変数 `IGNORE_CASE` が設定されていたら `-i` なしでも大文字小文字を無視する（`env::var`）
3. `search` で行番号も表示する（`-n` オプション）
4. 複数ファイルを `thread::scope` で並列に `stats` する（第12章）
5. 独自のエラー型 `enum AppError` を作り、`Display` と `Error` を実装して `Box<dyn Error>` を置き換える
6. `cargo clippy -p ch13_project` の指摘をすべて直す

## 確認クイズ
1. ロジックを `main.rs` ではなく lib に置く利点は？
2. `search` の戻り値に `'a` が必要な理由は？ `query` に `'a` を付けないのはなぜ？
3. `"こんにちは".len()` と `"こんにちは".chars().count()` の値は？
4. `fs::read_to_string(path)?` の `?` は、`run` の戻り値が `Result<String, Box<dyn Error>>` のとき何をする？
5. `cargo run -p ch13_project -- -i` の `--` は何のため？

<details><summary>答え</summary>

1. テストから直接呼べる・再利用できる・`main` が単純になる（責務の分離）
2. 戻り値の `&str` は `contents` の一部を借りているため、`contents` と結びつける必要がある。`query` は戻り値に含まれないので関係を書く必要がない
3. `15`（UTF-8 で 1 文字 3 バイト × 5）と `5`
4. `Ok` なら中身を取り出して続行、`Err(io::Error)` なら `Box<dyn Error>` に変換して即座に `return Err(...)` する
5. `--` 以降を cargo のオプションとしてではなく、プログラムへの引数として渡すため
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第12章 "An I/O Project: Building a Command Line Program"（この章の元ネタ）
- `rustup doc --book` → 第18章 "Patterns and Matching"（スライスパターン）
- `rustup doc --std` → `std::env`, `std::fs`, `std::process`, `std::error::Error`, `std::collections::HashMap`
- `rustup doc --std` → `str::lines`, `str::split_whitespace`, `str::strip_prefix`

## おわりに 🎉
ここまで来たら Rust の基礎は一通り身についています。次のステップ:
- 公式の本の残りの章（オブジェクト指向・高度な機能・Web サーバー作成）
- `rustup doc --rust-by-example` でたくさんの短い例を読む
- ネットに繋がる環境で `cargo add` を使い、`clap`（CLI）や `serde`（シリアライズ）などのクレートに触れる
