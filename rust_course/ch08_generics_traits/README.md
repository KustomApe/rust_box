# 第8章 ジェネリクス・トレイト・ライフタイム

## この章のゴール
- **ジェネリクス**で「型が違うだけの同じ処理」を1つにまとめられる
- **トレイト**で「振る舞いの約束」を定義・実装できる
- `impl Trait` と `dyn Trait` の違いがわかる
- **ライフタイム注釈**が何のためにあるか説明できる

## 1. ジェネリクス（型パラメータ）

`i32` 用と `f64` 用に同じ関数を2つ書くのは無駄です。型を引数のように扱うのがジェネリクス。

```rust
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0];
    for &item in list {
        if item > max { max = item; }
    }
    max
}

largest(&[1, 5, 3]);       // T = i32
largest(&['x', 'b']);      // T = char
```

- `<T>` … 型パラメータの宣言
- `T: PartialOrd + Copy` … **トレイト境界**。「T は比較できて、コピーできる型に限る」
  - 境界がないと `>` が使えない（どんな型か分からないので）

### 構造体・列挙型・メソッドでも使える

```rust
struct Point<T> { x: T, y: T }

impl<T> Point<T> {               // どの T でも使えるメソッド
    fn x(&self) -> &T { &self.x }
}

impl Point<f64> {                // f64 のときだけ使えるメソッド
    fn dist(&self) -> f64 { (self.x.powi(2) + self.y.powi(2)).sqrt() }
}
```

実は `Option<T>`、`Result<T, E>`、`Vec<T>` もすべてジェネリクスです。

> 💡 **ゼロコスト**: Rust はコンパイル時に使われた型ごとに専用コードを生成（単相化）するので、実行速度は手書きと同じです。

### where 句
境界が長くなったら `where` で分けて書けます。

```rust
fn show<T, U>(t: T, u: U) -> String
where
    T: std::fmt::Display,
    U: std::fmt::Debug,
{
    format!("{t} {u:?}")
}
```

## 2. トレイト

トレイトは「この型はこういうメソッドを持っている」という約束です（Java/TS のインターフェースに近い）。

```rust
trait Summary {
    fn author(&self) -> String;          // 実装必須
    fn summarize(&self) -> String {      // デフォルト実装（上書き可）
        format!("{}さんの投稿", self.author())
    }
}

struct Tweet { user: String }

impl Summary for Tweet {
    fn author(&self) -> String { format!("@{}", self.user) }
}
```

### トレイトを引数に取る

```rust
// 書き方1: impl Trait（シンプル）
fn notify(item: &impl Summary) { println!("{}", item.summarize()); }

// 書き方2: トレイト境界（上と同じ意味）
fn notify2<T: Summary>(item: &T) { println!("{}", item.summarize()); }
```

### 静的ディスパッチ vs 動的ディスパッチ

| | `impl Trait` / `<T: Trait>` | `dyn Trait` |
|---|---|---|
| 決定タイミング | コンパイル時 | 実行時（vtable 経由） |
| 速度 | 最速 | わずかにオーバーヘッド |
| 異なる型を混ぜる | ❌ | ✅ `Vec<Box<dyn Trait>>` |

```rust
let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Circle { radius: 1.0 }),
    Box::new(Rect { width: 2.0, height: 3.0 }),
];
```

### よく使う標準トレイト

| トレイト | できるようになること | 実装方法 |
|---|---|---|
| `Debug` | `{:?}` で表示 | `#[derive(Debug)]` |
| `Display` | `{}` で表示・`to_string()` | 手で `impl` |
| `Clone` / `Copy` | 複製 | `#[derive(Clone, Copy)]` |
| `PartialEq` / `Eq` | `==` | `#[derive(PartialEq)]` |
| `PartialOrd` / `Ord` | `<` `>`・ソート | `#[derive(PartialOrd)]` |
| `Default` | `T::default()` | `#[derive(Default)]` |
| `From` / `Into` | 型変換 | 手で `impl` |

Display の実装例:

```rust
use std::fmt;
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

## 3. ライフタイム

ライフタイムは「**参照がいつまで有効か**」を表す仕組みです。ほとんどの場合コンパイラが推論しますが、推論できないときに注釈 `'a` を書きます。

```rust
// ❌ コンパイルエラー: 戻り値が x と y のどちら由来か分からない
fn longest(x: &str, y: &str) -> &str { ... }

// ✅ 「戻り値は x と y の両方が生きている間だけ有効」と宣言
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

> ⚠️ ライフタイム注釈は寿命を **延ばす** ものではありません。関係をコンパイラに **説明する** だけです。

### ダングリング参照を防ぐ

```rust
let result;
{
    let s2 = String::from("短い");
    result = longest("長い文字列", &s2);
}   // s2 はここで破棄
println!("{result}"); // ❌ エラー: s2 が十分長く生きていない
```

### 省略規則（よくあるケースは書かなくていい）
1. 参照の引数それぞれに別のライフタイムが付く
2. 参照の引数が **1つだけ** なら、戻り値はそのライフタイム
3. `&self` があれば、戻り値は `self` のライフタイム

だから `fn first_word(s: &str) -> &str` は注釈なしで OK。

### 構造体に参照を持たせる

```rust
struct Excerpt<'a> { part: &'a str }   // Excerpt は part の参照元より長生きできない
```

### `'static`
プログラム終了まで有効な参照。文字列リテラル `"hello"` は `&'static str` です。

## サンプルを動かす

```sh
cargo run -p ch08_generics_traits --example 01_generics
cargo run -p ch08_generics_traits --example 02_traits
cargo run -p ch08_generics_traits --example 03_lifetimes
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（8-1 〜 8-8）。

| 番号 | 内容 |
|---|---|
| 8-1 | ジェネリック関数 `largest` |
| 8-2, 8-3 | ジェネリック構造体 `Pair<T>` のメソッド（条件付き impl） |
| 8-4 | トレイト `Shape` の実装とデフォルト実装の上書き |
| 8-5 | `dyn Shape` のスライスを扱う |
| 8-6 | `Display` の実装 |
| 8-7 | ライフタイム付き関数 `longest` |
| 8-8 | ジェネリックな `Stack<T>`（チャレンジ） |

```sh
../scripts/check.sh 8             # 自分の解答をテスト
../scripts/check.sh 8 --solution  # 模範解答をテスト
```

模範解答: `solutions/exercises.rs`

## 確認クイズ
1. `fn f<T>(a: T, b: T) -> bool { a == b }` がコンパイルエラーになるのはなぜ？
2. `Vec<impl Shape>` に `Circle` と `Rect` を混ぜて入れられないのはなぜ？代わりにどうする？
3. `fn get(s: &str, t: &str) -> &str` に注釈が必要で、`fn get(s: &str) -> &str` には不要なのはなぜ？
4. トレイトのデフォルト実装とは？

<details><summary>答え</summary>

1. T が `==` できる保証がないため。`T: PartialEq` の境界を付ける
2. `impl Trait` はコンパイル時に1つの具体的な型に決まるため。`Vec<Box<dyn Shape>>` を使う
3. 参照引数が2つあると戻り値がどちら由来か推論できない（省略規則2が使えない）。1つなら自動で決まる
4. トレイト側に書いたメソッドの既定の中身。実装側で書かなければそれが使われ、書けば上書きできる
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第10章 "Generic Types, Traits, and Lifetimes"、第18章 "Object-Oriented Programming Features"（dyn Trait）
- `rustup doc --std` → `std::fmt::Display`, `std::cmp::PartialOrd`
