# 第4章 構造体・メソッド

## この章のゴール
- `struct` で独自のデータ型を定義できる
- 構造体のインスタンスを作り、フィールドを読み書きできる
- `impl` ブロックで **メソッド** と **関連関数** を定義できる
- `&self` / `&mut self` / `self` の違いを第3章の所有権と結びつけて説明できる
- `#[derive(Debug)]` でデバッグ表示できる

---

## 1. 構造体の定義と生成

関連するデータをひとまとめにして名前を付けたものが **構造体（struct）** です。

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

インスタンスを作る:
```rust
let user1 = User {
    active: true,
    username: String::from("ferris"),
    email: String::from("ferris@example.com"),
    sign_in_count: 1,
};
println!("{}", user1.email);  // ドットでアクセス
```

フィールドを変更するには **インスタンス全体** を `mut` にします（一部のフィールドだけ `mut` にはできません）:
```rust
let mut user1 = User { /* ... */ };
user1.email = String::from("new@example.com");
```

### フィールド初期化省略記法
変数名とフィールド名が同じなら省略できます:
```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,        // username: username と同じ
        email,
        sign_in_count: 1,
    }
}
```

### 構造体更新記法 `..`
```rust
let user2 = User {
    email: String::from("another@example.com"),
    ..user1          // 残りは user1 から
};
```
⚠️ `username`（`String`）は user1 から user2 に **ムーブ** されます。以降 `user1.username` は使えません（Copy 型の `active` などは使えます）。

### タプル構造体とユニット様構造体
```rust
struct Color(u8, u8, u8);    // フィールド名なし。c.0, c.1, c.2 でアクセス
struct Meters(f64);          // 「ニュータイプ」: 単位を型で区別できる
struct AlwaysEqual;          // フィールドなし
```

`Color(0,0,0)` と `Point(0,0,0)` は中身が同じでも **別の型** として扱われ、取り違えをコンパイラが防いでくれます。

---

## 2. デバッグ表示 `#[derive(Debug)]`

構造体はそのままでは `println!("{:?}", x)` で表示できません。`derive` 属性を付けると自動で実装されます。

```rust
#[derive(Debug)]
struct Rectangle { width: u32, height: u32 }

let r = Rectangle { width: 30, height: 50 };
println!("{:?}", r);   // Rectangle { width: 30, height: 50 }
println!("{:#?}", r);  // 複数行で整形表示
dbg!(&r);              // [src/main.rs:5:5] &r = Rectangle { ... }（標準エラーに出力）
```

よく使う derive:

| derive | できるようになること |
|---|---|
| `Debug` | `{:?}` で表示 |
| `Clone` | `.clone()` で複製 |
| `Copy` | 代入でコピー（全フィールドが Copy の場合のみ） |
| `PartialEq` | `==` で比較 |
| `Default` | `Default::default()` で既定値 |

（`derive` の正体は第8章の「トレイト」で学びます）

---

## 3. メソッド

構造体に紐づいた関数を `impl` ブロックに書きます。

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

let r = Rectangle { width: 30, height: 50 };
println!("{}", r.area());   // メソッド呼び出し
```

### 第1引数 `self` の3つの形

| 書き方 | 意味 | 使いどころ |
|---|---|---|
| `&self` | 不変で借りる | 値を読むだけ（最も多い） |
| `&mut self` | 可変で借りる | フィールドを書き換える |
| `self` | 所有権を受け取る | 別の値に変換し、元はもう不要なとき |

```rust
impl Rectangle {
    fn area(&self) -> u32 { self.width * self.height }
    fn double_width(&mut self) { self.width *= 2; }
    fn into_tuple(self) -> (u32, u32) { (self.width, self.height) }
}

let mut r = Rectangle { width: 3, height: 4 };
r.area();            // OK
r.double_width();    // r が mut なので OK
let t = r.into_tuple();
// r.area();         // エラー: r はムーブ済み
```

これは第3章の所有権ルールそのものです。`&self` は `self: &Self` の省略形で、`Self` は impl 対象の型（ここでは `Rectangle`）を表します。

> **自動参照**: `r.area()` と書くと、Rust が自動で `(&r).area()` に変換します。C++ の `->` のような書き分けは不要です。

### 引数を追加する
```rust
impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

---

## 4. 関連関数（`self` を取らない関数）

`self` を取らない関数は **関連関数** と呼ばれ、`型名::関数名()` で呼びます。コンストラクタによく使います。

```rust
impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

let r = Rectangle::new(3, 4);
let s = Rectangle::square(5);
```

`String::from("...")` や `Vec::new()` もこの関連関数です。Rust には `new` という特別なキーワードはなく、慣習として `new` と名付けます。

---

## 5. カプセル化（さわり）

フィールドに `pub` を付けなければ、モジュールの外から直接アクセスできません（詳しくは第10章）。

```rust
pub struct BankAccount {
    pub owner: String,  // 外から読める
    balance: u64,       // 外から直接いじれない → メソッド経由で
}

impl BankAccount {
    pub fn balance(&self) -> u64 { self.balance }
    pub fn deposit(&mut self, amount: u64) { self.balance += amount; }
}
```
残高を勝手にマイナスにされるような不正な状態を防げます。

---

## サンプルを動かす

```sh
cargo run -p ch04_structs --example 01_define_struct
cargo run -p ch04_structs --example 02_methods
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（全8問）。構造体の定義は書いてあるので、`impl` の中身を実装します。

| 番号 | 内容 | ポイント |
|---|---|---|
| 4-1 | 長方形の面積 | `&self` |
| 4-2 | 収まるか判定 | 他のインスタンスを引数に |
| 4-3 | 正方形を作る | 関連関数, `Self` |
| 4-4 | 2点間の距離 | `f64` のメソッド |
| 4-5 | カウンター | `&mut self`, 非公開フィールド |
| 4-6 | 銀行口座 | `&str`→`String`, 条件付き更新 |
| 4-7 | 色を16進数に | タプル構造体, `format!` |
| 4-8 | 拡大（発展） | `self` を消費 |

```sh
../scripts/check.sh 4             # 自分の解答をテスト
../scripts/check.sh 4 --solution  # 模範解答をテスト
```

模範解答: `solutions/exercises.rs`

## 確認クイズ
1. `let user = User { ... }; user.email = ...;` がエラーになる理由は？
2. メソッドの第1引数 `&self`, `&mut self`, `self` はそれぞれどんなときに使う？
3. `Rectangle::new(1, 2)` と `rect.area()` の呼び方が違うのはなぜ？
4. 構造体更新記法 `User { email: e, ..user1 }` の後、`user1` 全体を使えないことがあるのはなぜ？
5. `struct Meters(f64);` と `struct Seconds(f64);` を定義するメリットは？

<details><summary>答え</summary>

1. `user` が `mut` でないから。フィールドを変更するにはインスタンス全体を `let mut` にする
2. `&self`: 読むだけ / `&mut self`: フィールドを変更する / `self`: 値を別のものに変換して元を使えなくする（消費する）
3. `new` は `self` を取らない関連関数なので `型名::` で呼ぶ。`area` は `self` を取るメソッドなのでインスタンスから `.` で呼ぶ
4. `String` など Copy でないフィールドが `user2` にムーブされ、`user1` が部分的にムーブ済みになるから
5. どちらも中身は `f64` だが別の型になるので、メートルと秒を取り違えて渡すミスをコンパイル時に防げる
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第5章 "Using Structs to Structure Related Data"
- `rustup doc --rust-by-example` → "Custom Types > Structures", "Functions > Methods"
- `rustup doc --std` → `std::fmt::Debug`, `f64::sqrt`
