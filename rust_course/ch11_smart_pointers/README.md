# 第11章 スマートポインタ（Box・Rc・RefCell・Deref・Drop）

## この章のゴール
- `Box<T>` で値をヒープに置き、再帰的なデータ構造（連結リスト・木）を作れる
- `Rc<T>` で 1 つの値を複数の所有者で共有できる
- `RefCell<T>` の「内部可変性」と、`Rc<RefCell<T>>` の組み合わせがわかる
- `Deref` / `Drop` トレイトがスマートポインタを支えていることを理解する

## 1. スマートポインタとは
**ポインタ** はメモリ上の場所（アドレス）を指す値です。Rust の参照 `&T` もポインタの一種ですが、
値を「借りる」だけで所有はしません。

**スマートポインタ** は「ポインタのように振る舞い、さらに追加の機能やメタデータを持つ構造体」です。
実は `String` や `Vec<T>` もスマートポインタです（ヒープ上のデータを所有し、容量などの情報を持つ）。

スマートポインタを特徴づけるのは 2 つのトレイトです。

| トレイト | 役割 |
|---|---|
| `Deref` | `*p` で中身にアクセスできる。`&p` を `&中身` として渡せる |
| `Drop` | スコープを抜けたときに後片付け（メモリ解放など）をする |

## 2. `Box<T>` — ヒープに置く
```rust
let b = Box::new(5);   // 5 はヒープに置かれ、b（スタック）はそのアドレスを持つ
println!("{}", *b + 1); // * で中身を取り出す
```
使いどころ:
1. **コンパイル時にサイズがわからない型**（再帰的な型）を使いたいとき
2. 大きなデータの所有権を、コピーせずに移したいとき
3. `Box<dyn Trait>` で「あるトレイトを実装した何か」を扱いたいとき（トレイトオブジェクト）

### 再帰的な型
```rust
enum List {
    Cons(i32, List), // ❌ error[E0072]: recursive type has infinite size
    Nil,
}
```
`List` の中に `List` がそのまま入ると、サイズが無限に大きくなってしまいます。
`Box<List>` にすると中身はヒープに置かれ、`List` 自体は「ポインタ 1 つ分」の大きさで済みます。

```rust
enum List {
    Cons(i32, Box<List>), // ✅
    Nil,
}
use List::{Cons, Nil};
let list = Cons(1, Box::new(Cons(2, Box::new(Nil))));
```

再帰的な型は再帰的な関数と相性が良いです:
```rust
impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(v, rest) => v + rest.sum(), // rest: &Box<List> もそのまま .sum() できる
            Nil => 0,
        }
    }
}
```

### 木構造
二分木も同じ考え方です:
```rust
enum Tree {
    Leaf,
    Node(Box<Tree>, i32, Box<Tree>),
}
```
`&mut self` のメソッド内で `*self = Tree::Node(...)` と書けば、**自分自身を丸ごと置き換え** られます（葉に値を挿入するときに使う）。

## 3. `Deref` — `*` の正体
```rust
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
```
`*my_box` と書くと、Rust は裏で `*(my_box.deref())` に変換します。

### 参照外し型強制（Deref coercion）
`&MyBox<String>` を `&str` を受け取る関数に渡すと、
`&MyBox<String>` → `&String` → `&str` と **自動で** 変換されます。
`String` を `&str` の引数に `&s` で渡せるのもこの仕組みのおかげです。

## 4. `Drop` — 後片付け
```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
```
- 値はスコープを抜けると自動で `drop` される（**宣言と逆の順番**）
- 早めに破棄したいときは `drop(x)`（`std::mem::drop`）を呼ぶ。`x.drop()` は直接呼べない
- ファイルを閉じる・ロックを解放する、なども Drop で行われる（RAII）

## 5. `Rc<T>` — 共有所有
所有者は通常 1 人ですが、グラフ構造のように **複数から同じデータを指したい** ことがあります。
`Rc<T>`（Reference Counted）は、参照の数を数えて、0 になったら解放します。

```rust
use std::rc::Rc;
let a = Rc::new(String::from("data"));
let b = Rc::clone(&a);           // 中身はコピーしない。カウントだけ +1
println!("{}", Rc::strong_count(&a)); // 2
```
- `Rc::clone(&a)` は `a.clone()` と同じですが、「深いコピーではない」ことが読み手に伝わるのでこちらが慣習
- `Rc<T>` の中身は **読み取り専用**（複数人で書き換えるとデータ競合のもと）
- **シングルスレッド専用**。スレッド間では `Arc<T>`（第12章）を使う
- `Rc` 同士で循環参照を作るとメモリリークする → `Weak<T>` で回避

## 6. `RefCell<T>` — 内部可変性
借用ルール「可変参照は 1 つだけ、または不変参照をいくつでも」は通常 **コンパイル時** にチェックされます。
`RefCell<T>` はこのチェックを **実行時** に行うことで、`&self` しかなくても中身を書き換えられるようにします。

```rust
use std::cell::RefCell;
let cell = RefCell::new(5);
*cell.borrow_mut() += 1;      // 可変借用
println!("{}", cell.borrow()); // 不変借用 → 6
```
- ルール違反（`borrow_mut` 中にもう一度 `borrow_mut` など）は **panic**
- 失敗を値で受け取りたいなら `try_borrow` / `try_borrow_mut`

### 定番: `Rc<RefCell<T>>`
「複数の所有者」×「書き換え可能」 = `Rc<RefCell<T>>`
```rust
let shared = Rc::new(RefCell::new(vec![]));
let a = Rc::clone(&shared);
a.borrow_mut().push(1);
shared.borrow_mut().push(2);
println!("{:?}", shared.borrow()); // [1, 2]
```

## 7. 早見表

| 型 | 所有者 | 書き換え | チェック | スレッド |
|---|---|---|---|---|
| `Box<T>` | 1 | `mut` なら可 | コンパイル時 | 安全（中身次第） |
| `Rc<T>` | 複数 | 不可 | コンパイル時 | ❌ |
| `RefCell<T>` | 1 | `&self` でも可 | **実行時** | ❌ |
| `Rc<RefCell<T>>` | 複数 | 可 | 実行時 | ❌ |
| `Arc<Mutex<T>>` | 複数 | 可 | 実行時（ロック） | ✅（第12章） |

## サンプルを動かす
```sh
cargo run -p ch11_smart_pointers --example 01_box_and_list
cargo run -p ch11_smart_pointers --example 02_rc_refcell
cargo run -p ch11_smart_pointers --example 03_drop_deref
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（全 7 問）。

| 番号 | 内容 |
|---|---|
| 11-1 | `boxed_sum`: Box の中身の合計 |
| 11-2 | `List::from_slice`: スライスから連結リストを作る |
| 11-3 | `List::sum` / `List::len`: 再帰で集計 |
| 11-4 | `Tree::insert` / `Tree::to_sorted_vec`: 二分探索木 |
| 11-5 | `make_shared`: `Rc` で共有 |
| 11-6 | `increment_all`: `Rc<RefCell<i32>>` を書き換える |
| 11-7 | `MyBox` に `Deref`、`DropLogger` に `Drop` を実装 |

```sh
../scripts/check.sh 11             # 自分の解答をテスト
../scripts/check.sh 11 --solution  # 模範解答をテスト（答え合わせ）
```

模範解答: `solutions/exercises.rs`（まずは自力で！）

## 確認クイズ
1. `enum List { Cons(i32, List), Nil }` がコンパイルできないのはなぜ？
2. `Rc::clone(&a)` は中身の `String` を複製する？
3. 次のコードは何が起きる？
   ```rust
   let c = RefCell::new(1);
   let a = c.borrow_mut();
   let b = c.borrow_mut();
   ```
4. `{ let x = Noisy("x"); let y = Noisy("y"); }` のとき、どちらが先に drop される？
5. `Rc<T>` をスレッド間で共有したい。代わりに何を使う？

<details><summary>答え</summary>

1. `List` の中に `List` が直接入るのでサイズが無限になる。`Box<List>` にすればポインタ分のサイズで済む
2. しない。参照カウントを 1 増やすだけ（安価）
3. コンパイルは通るが、実行時に `already borrowed` で panic する（RefCell は実行時チェック）
4. `y` が先（宣言と逆順）
5. `Arc<T>`（Atomic Reference Counted）。書き換えるなら `Arc<Mutex<T>>`
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第15章 "Smart Pointers"
- `rustup doc --std` → `std::boxed::Box`, `std::rc::Rc`, `std::cell::RefCell`, `std::ops::Deref`, `std::ops::Drop`
- `rustup doc --std` → `std::rc::Weak`（循環参照の回避）
