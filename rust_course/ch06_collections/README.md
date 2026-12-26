# 第6章 コレクション（Vec・String・HashMap）

## この章のゴール
- `Vec<T>` で可変長の配列を扱える
- `String` と `&str` の違いを理解し、UTF-8 文字列を正しく扱える
- `HashMap<K, V>` でキーと値の対応表を作れる（`entry` API を使える）

コレクションのデータは **ヒープ** に置かれ、実行時に伸び縮みできます。
第3章の所有権ルールがそのまま適用されるので、「誰が所有し、誰が借りているか」を意識しましょう。

## 1. Vec<T> ― 可変長配列

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);
let w = vec![1, 2, 3];       // マクロで初期化
```

### 要素の読み取り

```rust
let third = v[2];            // 範囲外なら panic
let third = v.get(2);        // Option<&i32>。範囲外なら None
```

**安全に読みたいなら `get`**、「絶対に範囲内」と分かっているなら `[]` を使います。

### 走査

```rust
for x in &v { println!("{x}"); }       // 読むだけ（借用）
for x in &mut v { *x += 1; }           // 書き換える（可変借用）
for x in v { /* v は消費され以後使えない */ }
```

### よく使うメソッド

| メソッド | 意味 |
|---|---|
| `push(x)` / `pop()` | 末尾に追加 / 末尾を取り出す（`Option`） |
| `insert(i, x)` / `remove(i)` | 位置指定で追加 / 削除 |
| `len()` / `is_empty()` | 長さ / 空か |
| `contains(&x)` | 含むか |
| `sort()` / `reverse()` | 並べ替え |
| `iter()` | イテレータ（第9章） |
| `&v[1..3]` | スライス（一部を借用） |

### 借用ルールに注意

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];   // 不変借用
v.push(4);           // ❌ 可変借用（再確保で first が無効になる可能性）
println!("{first}");
```

`push` でメモリが再確保されると `first` が指す先が消えるかもしれないため、コンパイラが止めてくれます。

### 引数は `&[T]` で受けるのが定石
`&Vec<i32>` より `&[i32]`（スライス）で受けると、Vec・配列・部分スライスのどれでも渡せます。

```rust
fn sum(nums: &[i32]) -> i32 { /* ... */ }
sum(&vec![1, 2]);
sum(&[1, 2, 3]);
```

## 2. String と &str

| 型 | 中身 | 所有 | 変更 |
|---|---|---|---|
| `String` | ヒープ上の UTF-8 バイト列 | 所有する | できる |
| `&str` | どこかにある UTF-8 への参照 | 借用 | できない |

```rust
let s1: &str = "hello";              // 文字列リテラルは &str
let s2: String = String::from("hi"); // or "hi".to_string()
let r: &str = &s2;                   // String → &str は & で借用するだけ
```

関数の引数は `&str` で受けると、`String` も `&str` も渡せて便利です。

### 連結

```rust
let mut s = String::from("foo");
s.push_str("bar");    // 文字列を追加
s.push('!');          // 1文字追加
let a = String::from("a");
let b = String::from("b");
let c = a + &b;       // a はムーブされ以後使えない。b は借用
let d = format!("{c}-{b}"); // 所有権を奪わない（おすすめ）
```

### UTF-8 とインデックス
Rust の文字列は UTF-8 なので、**`s[0]` のような添字アクセスはできません**。日本語は1文字3バイトなど、文字とバイトが一致しないからです。

```rust
let s = "こんにちは";
s.len();             // 15（バイト数）
s.chars().count();   // 5（文字数）
for c in s.chars() { /* 1文字ずつ（char 型） */ }
&s[0..3];            // "こ"（バイト範囲。文字の途中で切ると panic）
```

### 便利メソッド
`trim`, `to_uppercase`, `to_lowercase`, `replace`, `contains`, `starts_with`, `split`, `split_whitespace`, `lines`, `parse::<T>()` など。

## 3. HashMap<K, V>

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Red"), 50);

let blue = scores.get("Blue");        // Option<&i32>
let blue = scores.get("Blue").copied().unwrap_or(0);

for (k, v) in &scores { println!("{k}: {v}"); } // 順序は不定
```

### entry API ― 「なければ入れる」「あれば更新」

```rust
// なければ 0 を入れて、その値への可変参照を得る
let count = map.entry(word).or_insert(0);
*count += 1;

// 1行で
*map.entry(word).or_insert(0) += 1;

// 値が Vec などのとき（Default 値で挿入）
map.entry(key).or_default().push(item);
```

### 所有権
`insert` すると `String` などのキー・値は **HashMap にムーブ** されます。`i32` のような `Copy` 型はコピーされます。

### HashSet
値の重複を許さない集合。`contains` が高速です。

```rust
use std::collections::HashSet;
let mut seen = HashSet::new();
seen.insert(3);
seen.contains(&3); // true
```

## サンプルを動かす

```sh
cargo run -p ch06_collections --example 01_vec
cargo run -p ch06_collections --example 02_string
cargo run -p ch06_collections --example 03_hashmap
```

## 演習
`src/exercises.rs` の `todo!()` を埋めてください（8問：Vec → String → HashMap の順）。

```sh
../scripts/check.sh 6             # 自分の解答をテスト
../scripts/check.sh 6 --solution  # 模範解答をテスト（答え合わせ）
```

特定の演習だけ試すには: `cargo test -p ch06_collections ex6_6`

模範解答: `solutions/exercises.rs`（まずは自力で！）

## 確認クイズ
1. `v[10]` と `v.get(10)` の違いは？
2. `"日本".len()` はいくつ？ `"日本".chars().count()` は？
3. 次のコードはなぜエラー？
   ```rust
   let s1 = String::from("a");
   let s2 = s1 + "b";
   println!("{s1}");
   ```
4. 関数の引数を `&String` ではなく `&str` にするメリットは？
5. 単語の出現回数を数えるとき、`entry(...).or_insert(0)` を使うと何が嬉しい？

<details><summary>答え</summary>

1. `v[10]` は範囲外だと panic、`v.get(10)` は `None` を返す
2. `len()` は 6（UTF-8 で1文字3バイト）、`chars().count()` は 2
3. `+` 演算子は左辺 `s1` の所有権を奪う（ムーブ）ので、以後 `s1` は使えない。`format!` を使うか `s1.clone()` する
4. `String`（`&s` で自動変換）も文字列リテラルも受け取れて汎用的
5. 「キーがなければ0で初期化、あればその値」を1回の検索で書け、存在チェックの if が不要になる
</details>

## 公式ドキュメント（オフライン）
- `rustup doc --book` → 第8章 "Common Collections"
- `rustup doc std::vec::Vec` / `rustup doc std::string::String` / `rustup doc std::collections::HashMap`
- `rustup doc std::collections` → 各コレクションの使い分け表
