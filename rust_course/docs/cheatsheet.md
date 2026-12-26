# Rust 文法チートシート

## 変数
```rust
let x = 5;              // 不変
let mut y = 5;          // 可変
const MAX: u32 = 100;   // 定数（型必須）
let x = x + 1;          // シャドーイング
```

## 主な型
| 種類 | 型 |
|---|---|
| 整数 | `i8 i16 i32 i64 i128 isize` / `u8 … usize` |
| 浮動小数 | `f32 f64` |
| 真偽 | `bool` |
| 文字 | `char`（4バイト、Unicode） |
| 文字列 | `&str`（借用）/ `String`（所有） |
| タプル | `(i32, f64)` |
| 配列 | `[i32; 3]`（固定長）/ `Vec<i32>`（可変長） |

## 関数
```rust
fn add(a: i32, b: i32) -> i32 { a + b }
```

## 制御フロー
```rust
let n = if x > 0 { 1 } else { -1 };
for i in 0..10 { }        // 0〜9
for i in 0..=10 { }       // 0〜10
while cond { }
let v = loop { break 42; };
```

## 所有権
```rust
let s2 = s1;          // ムーブ（s1 は使えなくなる）
let s2 = s1.clone();  // 深いコピー
fn f(s: &String)      // 不変借用（いくつでも）
fn g(s: &mut String)  // 可変借用（同時に1つだけ）
```

## 構造体・列挙型
```rust
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }
impl Point {
    fn new(x: i32, y: i32) -> Self { Self { x, y } }
    fn len2(&self) -> i32 { self.x * self.x + self.y * self.y }
}
enum Shape { Circle(f64), Rect { w: f64, h: f64 } }
match shape {
    Shape::Circle(r) => 3.14 * r * r,
    Shape::Rect { w, h } => w * h,
}
```

## Option / Result
```rust
let a: Option<i32> = Some(1);   // or None
let b: Result<i32, String> = Ok(1); // or Err(..)
if let Some(v) = a { }
let v = b?;                       // Err なら即 return
a.unwrap_or(0); a.map(|x| x * 2);
```

## コレクション
```rust
let mut v = vec![1, 2, 3]; v.push(4);
let mut m = std::collections::HashMap::new();
m.insert("a", 1);
*m.entry("b").or_insert(0) += 1;
```

## トレイト・ジェネリクス
```rust
trait Speak { fn speak(&self) -> String; }
impl Speak for Dog { fn speak(&self) -> String { "Wan".into() } }
fn loudest<T: PartialOrd + Copy>(xs: &[T]) -> T { … }
fn show(x: &impl std::fmt::Display) { }
```

## イテレータ
```rust
v.iter().map(|x| x * 2).filter(|x| *x > 2).collect::<Vec<_>>();
v.iter().sum::<i32>();
v.iter().enumerate();  v.iter().zip(w.iter());
```

## スマートポインタ・並行
```rust
Box::new(x)    Rc::new(x)    RefCell::new(x)    Arc::new(Mutex::new(x))
std::thread::spawn(move || { … }).join().unwrap();
let (tx, rx) = std::sync::mpsc::channel();
```

## よく出るエラー
| 番号 | 意味 | 対処 |
|---|---|---|
| E0382 | ムーブ済みの値を使った | 参照 `&` で渡す / `.clone()` |
| E0499 | 可変借用が同時に2つ | スコープを分ける |
| E0502 | 不変借用中に可変借用 | 借用の使用を終えてから変更 |
| E0308 | 型が合わない | 型を揃える / 変換する |
| E0106 | ライフタイム指定が必要 | `<'a>` を付ける |

詳細: `rustc --explain E0382`
