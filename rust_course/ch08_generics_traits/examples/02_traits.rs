// 実行: cargo run -p ch08_generics_traits --example 02_traits
use std::fmt;

// トレイト = 「この型はこういう振る舞いができる」という約束（他言語のインターフェース）
trait Summary {
    fn author(&self) -> String;
    // デフォルト実装
    fn summarize(&self) -> String {
        format!("{}さんの投稿を読む…", self.author())
    }
}

struct Tweet {
    user: String,
    text: String,
}

struct Article {
    title: String,
    writer: String,
}

impl Summary for Tweet {
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
    fn summarize(&self) -> String {
        format!("{}: {}", self.author(), self.text)
    }
}

impl Summary for Article {
    fn author(&self) -> String {
        self.writer.clone()
    }
    // summarize はデフォルト実装を使う
}

// 標準トレイト Display を実装すると println!("{}") で表示できる
impl fmt::Display for Article {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "『{}』 by {}", self.title, self.writer)
    }
}

// 静的ディスパッチ: impl Trait（コンパイル時に型ごとのコードが生成される）
fn notify(item: &impl Summary) {
    println!("速報! {}", item.summarize());
}

// 動的ディスパッチ: dyn Trait（異なる型を1つのVecに入れられる）
fn print_all(items: &[Box<dyn Summary>]) {
    for it in items {
        println!("- {}", it.summarize());
    }
}

fn main() {
    let t = Tweet { user: "ferris".into(), text: "Rust楽しい".into() };
    let a = Article { title: "所有権入門".into(), writer: "山田".into() };
    notify(&t);
    notify(&a);
    println!("{a}");

    let items: Vec<Box<dyn Summary>> = vec![Box::new(t), Box::new(a)];
    print_all(&items);
}
