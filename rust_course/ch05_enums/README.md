# 第5章 列挙型（enum）と match

## この章のゴール
- `enum` で「いくつかの可能性のうちどれか1つ」を表現できる
- `match` で全パターンを漏れなく処理できる
- `Option<T>` で「値がないかもしれない」を安全に扱える
- `if let` / `let else` / `while let` を使い分けられる

## 1. 列挙型（enum）とは
「方向は東西南北のどれか」「図形は円か長方形か三角形」のように、**取りうる値の候補が決まっている型**を作れます。

```rust
enum Direction {
    North,
    East,
    South,
    West,
}

let d = Direction::North; // 型名::バリアント名 で値を作る
```

### データを持つバリアント
Rust の enum は、バリアントごとに **違う形のデータ** を持たせられます（他言語の enum より強力）。

```rust
enum Message {
    Quit,                       // データなし
    Move { x: i32, y: i32 },    // 構造体のような名前付きフィールド
    Write(String),              // タプルのような1要素
    ChangeColor(u8, u8, u8),    // タプルのような3要素
}

let m = Message::Move { x: 1, y: 2 };
let w = Message::Write(String::from("hi"));
```

enum にも `impl` でメソッドを定義できます（第4章の構造体と同じ）。

```rust
impl Message {
    fn is_quit(&self) -> bool {
        matches!(self, Message::Quit)
    }
}
```

### `#[derive(...)]`
`#[derive(Debug, Clone, Copy, PartialEq)]` を付けると、`{:?}` 表示・複製・`==` 比較が自動で使えるようになります。

## 2. match 式
`match` は値をパターンと順番に照合し、最初に合った腕（arm）を実行します。

```rust
fn value(coin: Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {   // 中のデータを変数に束縛できる
            println!("{state}");
            25
        }
    }
}
```

**重要ポイント**
1. **網羅性**: 全パターンを書かないとコンパイルエラー。バリアントを追加したとき、処理漏れをコンパイラが教えてくれる
2. **式**: `match` は値を返す。`let x = match ... { ... };`
3. **`_`**: 「その他すべて」にマッチするワイルドカード

### いろいろなパターン

```rust
match n {
    0 => "ゼロ",
    1 | 2 => "1か2",              // OR
    3..=9 => "3〜9",              // 範囲（両端含む）
    x if x < 0 => "負",           // マッチガード（追加条件）
    _ => "それ以外",
}

match point {                      // タプルの分解
    (0, 0) => println!("原点"),
    (x, 0) => println!("x軸上 {x}"),
    (_, y) => println!("y = {y}"),
}
```

### 参照に対する match
`&Shape` のような参照を match すると、中の値は自動的に参照（`&f64` など）として束縛されます。
数値演算はそのまま書けるので、初心者のうちはあまり意識しなくて大丈夫です。

```rust
fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Rectangle { width, height } => width * height, // width: &f64
        // ...
    }
}
```

## 3. Option<T> ― null のない世界
Rust には `null` がありません。代わりに標準ライブラリの enum を使います。

```rust
enum Option<T> {
    Some(T),  // 値がある
    None,     // 値がない
}
```

`Option<i32>` と `i32` は **別の型** なので、「None チェックを忘れて使う」ことがコンパイル時に防がれます。

```rust
fn safe_div(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

match safe_div(10, 2) {
    Some(v) => println!("答え {v}"),
    None => println!("0 で割れません"),
}
```

### よく使うメソッド

| メソッド | 意味 |
|---|---|
| `opt.is_some()` / `is_none()` | 値があるか |
| `opt.unwrap()` | 中身を取り出す。None なら **panic** |
| `opt.expect("msg")` | unwrap + エラーメッセージ |
| `opt.unwrap_or(default)` | None ならデフォルト値 |
| `opt.map(\|x\| x * 2)` | Some の中身だけ変換 |
| `opt.and_then(f)` | f も Option を返すときの連結 |

## 4. if let / let else / while let
1つのパターンだけ気にするときは `match` より簡潔に書けます。

```rust
// if let: マッチしたときだけ実行
if let Some(v) = safe_div(10, 2) {
    println!("{v}");
} else {
    println!("失敗");
}

// let else: マッチしなければ早期リターン（else 側は必ず抜ける）
let Some(v) = safe_div(10, 2) else {
    return;
};

// while let: マッチする間ループ
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{top}");
}

// matches!: マッチするかを bool で
let is_lower = matches!(c, 'a'..='z');
```

## サンプルを動かす

```sh
cargo run -p ch05_enums --example 01_enum_match
cargo run -p ch05_enums --example 02_option
cargo run -p ch05_enums --example 03_while_let
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（8問、後半ほど難しい）。

```sh
../scripts/check.sh 5             # 自分の解答をテスト
../scripts/check.sh 5 --solution  # 模範解答をテスト（答え合わせ）
```

特定の演習だけ試すには: `cargo test -p ch05_enums ex5_3`

模範解答: `solutions/exercises.rs`（まずは自力で！）

## 確認クイズ
1. 次のコードはなぜコンパイルエラーになる？
   ```rust
   enum Light { Red, Yellow, Green }
   fn next(l: Light) -> Light {
       match l {
           Light::Red => Light::Green,
           Light::Green => Light::Yellow,
       }
   }
   ```
2. `let x: i32 = Some(5);` がエラーになるのはなぜ？
3. `Option::unwrap()` を多用すべきでない理由は？
4. `if let` と `match` はどう使い分ける？

<details><summary>答え</summary>

1. `Light::Yellow` の腕がなく、match が網羅的でないため（error[E0004]）
2. `Some(5)` は `Option<i32>` 型で `i32` とは別の型だから。`match` などで取り出す必要がある
3. `None` のときに panic してプログラムが落ちるため。`match` / `unwrap_or` / `?` などで扱う
4. 1つのパターンだけ処理したいなら `if let`、複数パターンを網羅的に処理したいなら `match`
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第6章 "Enums and Pattern Matching"、第19章 "Patterns and Matching"
- `rustup doc std::option::Option` → Option のメソッド一覧
