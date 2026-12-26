# 第3章 所有権・借用・スライス

> Rust を Rust たらしめる、いちばん大事な章です。ここを越えれば Rust の半分は理解したと言えます。
> 最初は戸惑って当然。コンパイラのエラーを「先生」だと思って読み進めましょう。

## この章のゴール
- **所有権（ownership）** の3つのルールを説明できる
- **ムーブ** と **コピー** と **クローン** の違いがわかる
- **参照（`&`）** と **可変参照（`&mut`）** を使い分けられる
- **借用ルール** を守ったコードが書け、違反したときのエラーを読める
- **スライス**（`&str`, `&[T]`）を使える

---

## 1. なぜ所有権が必要なのか

プログラムが使うメモリには大きく2種類あります。

| | スタック | ヒープ |
|---|---|---|
| 置かれるもの | サイズが決まっている値（`i32`, `bool`, `char` など） | 実行時にサイズが変わる値（`String`, `Vec` の中身など） |
| 速さ | 速い | 比較的遅い |
| 解放 | 関数を抜けると自動 | **誰かが解放しないといけない** |

ヒープの解放方法は言語によって違います:
- C/C++: プログラマが手動で `free` → 解放忘れ（メモリリーク）、二重解放、解放後の使用（use-after-free）のバグ
- Java/Python/Go: ガベージコレクタ（GC）が自動で → 実行時コストがかかる
- **Rust: 「所有権」のルールでコンパイル時に解放タイミングを決める** → 安全かつ実行時コストゼロ

## 2. 所有権の3つのルール

1. Rust の各値は、**所有者（owner）** と呼ばれる変数を持つ
2. 所有者は **同時に1つだけ**
3. 所有者がスコープを抜けると、値は **破棄（drop）** される

```rust
{
    let s = String::from("hello"); // s が所有者
    // s を使う
} // ← スコープ終了。s が drop され、ヒープのメモリが解放される
```

## 3. ムーブ（所有権の移動）

```rust
let s1 = String::from("hello");
let s2 = s1;          // 所有権が s1 から s2 へ「ムーブ」
println!("{s1}");     // エラー！ s1 はもう無効
```

なぜ? `String` は「ヒープへのポインタ・長さ・容量」をスタックに持っています。`s2 = s1` でこの3つだけがコピーされると、2つの変数が同じヒープを指してしまい、スコープ終了時に **二重解放** が起きます。
そこで Rust は `s1` を **無効化** します。これがムーブです。

```
s1 (無効) ─┐
           ×
s2 ────────┴──→ [ h e l l o ]  (ヒープ)
```

### 関数に渡してもムーブする
```rust
fn takes(s: String) { /* ... */ } // s はここで drop

let s = String::from("hi");
takes(s);
// println!("{s}"); // エラー: s はムーブ済み
```

関数から値を返すと、所有権は呼び出し元に戻ります:
```rust
fn give_back(s: String) -> String { s }
```

### コピー（Copy 型）
整数・浮動小数点・`bool`・`char`、およびそれらだけからなるタプルは **`Copy` 型** です。
スタックだけで完結しコピーが安いので、代入しても元の変数は使えます。

```rust
let a = 5;
let b = a;           // コピー
println!("{a} {b}"); // OK
```

### クローン（明示的な深いコピー）
ヒープのデータごと複製したいときは `.clone()` を使います。コストがかかることがコードから見えるのがポイントです。

```rust
let s1 = String::from("hello");
let s2 = s1.clone();
println!("{s1} {s2}"); // OK
```

---

## 4. 参照と借用

毎回所有権を渡して返すのは面倒です。そこで **参照（reference）** を使って値を「借りる」ことができます。

```rust
fn calc_len(s: &String) -> usize {  // &String = String への参照
    s.len()
} // s は参照なので、ここで drop されない

let s = String::from("hello");
let len = calc_len(&s);  // &s で参照を作って渡す（借用）
println!("{s} は {len} バイト"); // s はまだ使える！
```

### 可変参照 `&mut`
借りた値を書き換えるには `&mut` を使います。元の変数も `mut` である必要があります。

```rust
fn change(s: &mut String) {
    s.push_str(", world");
}

let mut s = String::from("hello");
change(&mut s);
```

参照先の値そのものを読み書きするときは `*`（参照外し）を使います:
```rust
let mut x = 10;
let r = &mut x;
*r += 1;   // x は 11
```
（メソッド呼び出し `s.push_str()` では自動で参照外しされるので `*` は不要です）

### 🔑 借用ルール（超重要）
ある時点において、次の **どちらか一方だけ** が許されます。

- **不変参照 `&T` をいくつでも**
- **可変参照 `&mut T` をただ1つだけ**

そして、**参照は常に有効でなければならない**（ダングリング参照は作れない）。

> 覚え方: **「みんなで読む」か「1人で書く」か**。読んでいる最中に誰かが書き換えたら困る、という当たり前のルールです。
> これにより **データ競合がコンパイル時に防がれます**。

参照の有効期間は「最後に使われた場所」までです（NLL: Non-Lexical Lifetimes）:
```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;
println!("{r1} {r2}");  // r1, r2 はここで使い終わり
let r3 = &mut s;        // OK! もう不変参照は使われない
r3.push('!');
```

---

## 5. コンパイラエラーの読み方 🔍

所有権まわりのエラーは最初によく出会います。エラーメッセージは非常に親切なので、**矢印と注釈を上から順に読む** のがコツです。

### E0382: ムーブ後の使用（borrow of moved value）

```rust
let s1 = String::from("hello");
let s2 = s1;
println!("{s1}");
```
```
error[E0382]: borrow of moved value: `s1`
 --> e1.rs:4:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |     println!("{s1}");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```
読み方:
- `move occurs because ... does not implement the Copy trait` → `String` は Copy じゃないからムーブされるよ
- `value moved here` → 3行目でムーブした
- `value borrowed here after move` → なのに4行目で使っている
- `help:` → 解決策の提案（`clone()`）

**直し方**: ① `clone()` する ② `let s2 = &s1;` と参照にする ③ そもそも `s1` を後で使わない

### E0499: 可変参照が2つ（cannot borrow as mutable more than once）

```rust
let mut s = String::from("hello");
let r1 = &mut s;
let r2 = &mut s;
println!("{r1}, {r2}");
```
```
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> e2.rs:4:14
  |
3 |     let r1 = &mut s;
  |              ------ first mutable borrow occurs here
4 |     let r2 = &mut s;
  |              ^^^^^^ second mutable borrow occurs here
5 |     println!("{r1}, {r2}");
  |                -- first borrow later used here
```
読み方: 1つ目の可変借用（3行目）が5行目まで生きているのに、4行目で2つ目を作っている。

**直し方**: 1つ目を使い終わってから2つ目を作る。または同時に必要ない設計にする。

### E0502: 不変参照中に可変借用（cannot borrow as mutable because it is also borrowed as immutable）

```rust
let mut s = String::from("hello");
let r1 = &s;
s.push_str(" world");   // push_str は &mut self を要求する
println!("{r1}");
```
```
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
 --> e3.rs:4:5
  |
3 |     let r1 = &s;
  |              -- immutable borrow occurs here
4 |     s.push_str(" world");
  |     ^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{r1}");
  |                -- immutable borrow later used here
```
読み方: `r1` が読んでいる最中（3〜5行目）に `s` を書き換えようとしている。
もし許されると、`push_str` でヒープが再確保されて `r1` が古いメモリを指す危険があります。

**直し方**: `println!("{r1}");` を `push_str` の前に移動する。

> 💡 どのエラーも `rustc --explain E0502` のように実行すると、オフラインで詳しい解説と例が読めます。

---

## 6. スライス

**スライス** はコレクションの一部（または全体）への参照です。所有権を持ちません。

### 文字列スライス `&str`
```rust
let s = String::from("hello world");
let hello = &s[0..5];   // "hello"
let world = &s[6..];    // "world"   （末尾まで）
let all   = &s[..];     // 全体
```
- 範囲は **バイト単位**。日本語（UTF-8で1文字3バイト）の途中で切ると panic します
- 文字列リテラル `"abc"` の型も `&str` です

#### `String` と `&str` の使い分け
| 型 | 所有権 | 変更 | 用途 |
|---|---|---|---|
| `String` | 持つ | できる（`mut` なら） | 文字列を作る・保持する |
| `&str` | 持たない（借用） | できない | 文字列を読む・受け取る |

関数の引数は **`&str` にしておくのが定石** です。`&String` は自動で `&str` に変換されるので、`String` もリテラルも渡せます。

```rust
fn first_word(s: &str) -> &str { /* ... */ }

first_word(&my_string); // OK
first_word("literal");  // OK
```

### 配列スライス `&[T]`
```rust
let a = [1, 2, 3, 4, 5];
let part: &[i32] = &a[1..3];   // [2, 3]

fn sum(nums: &[i32]) -> i32 { /* ... */ }
sum(&a);          // 配列
sum(&vec![1, 2]); // Vec
```

### スライスが守ってくれること
```rust
let mut s = String::from("hello world");
let word = first_word(&s);  // s の一部を借用
s.clear();                  // エラー E0502！ word が使用中
println!("{word}");
```
`word` が指す先を消してしまうバグを、コンパイラが止めてくれます。

---

## サンプルを動かす

```sh
cargo run -p ch03_ownership --example 01_move_clone
cargo run -p ch03_ownership --example 02_borrowing
cargo run -p ch03_ownership --example 03_slices
```
サンプル中のコメントアウトされた行（`// ← エラー`）を外して `cargo build` し、実際のエラーメッセージを読んでみましょう。

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（全8問）。**引数の型（`String` / `&String` / `&mut String` / `&str` / `&[i32]`）に注目** して解きましょう。

| 番号 | 内容 | ポイント |
|---|---|---|
| 3-1 | バイト長 | 不変参照 `&` |
| 3-2 | "!" を追加 | 可変参照 `&mut` |
| 3-3 | 大文字化 | 所有権を受け取る |
| 3-4 | スライスの合計 | `&[i32]` |
| 3-5 | 全要素を2倍 | `&mut [i32]`, `*` |
| 3-6 | 最初の単語 | `&str` スライス |
| 3-7 | 最長の単語 | `split_whitespace` |
| 3-8 | 半分に分割（発展） | スライスを返す |

```sh
../scripts/check.sh 3             # 自分の解答をテスト
../scripts/check.sh 3 --solution  # 模範解答をテスト
```

模範解答: `solutions/exercises.rs`

## 確認クイズ
1. 次のうちムーブが起きるのはどれ？ (a) `let b = a;`（`a: i32`） (b) `let b = a;`（`a: String`） (c) `let b = &a;`
2. 次のコードはコンパイルできる？
   ```rust
   let mut v = vec![1, 2, 3];
   let first = &v[0];
   v.push(4);
   println!("{first}");
   ```
3. 関数の引数を `&String` ではなく `&str` にすると良い理由は？
4. `let s = "こんにちは"; &s[0..2]` を実行するとどうなる？
5. ダングリング参照とは何？ 次の関数はなぜコンパイルできない？
   ```rust
   fn dangle() -> &String {
       let s = String::from("hi");
       &s
   }
   ```

<details><summary>答え</summary>

1. (b)。(a) は `i32` が Copy 型なのでコピー、(c) は参照を作るだけ
2. できない（E0502）。`push` で Vec の中身が再確保されると `first` が無効なメモリを指す可能性があるため
3. `&String` も文字列リテラルも渡せて汎用的だから（`&String` → `&str` は自動変換される）
4. panic する。「こ」は3バイトなので、2バイト目は文字の境界ではない
5. 解放済みのメモリを指す参照のこと。`s` は関数終了時に drop されるのに、その参照を返そうとしている。`String` そのものを返せば（`-> String`, `s`）解決する
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第4章 "Understanding Ownership"
- `rustc --explain E0382` / `E0499` / `E0502` → エラーの詳細解説
- `rustup doc --rust-by-example` → "Scoping rules"（RAII, Ownership and moves, Borrowing）
- `rustup doc --std` → `String`, `str`, `slice` のページ
