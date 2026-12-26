// 実行: cargo run -p ch13_project --example 02_library_demo --features solution
// （自分の実装で動かすときは --features solution を外す）
// ライブラリとして公開した関数を、CLI を通さずに直接使う例。
use ch13_project::*;

fn main() {
    let text = include_str!("../poem.txt"); // コンパイル時にファイルを埋め込む

    println!("== stats ==\n{:?}\n", stats(text));

    println!("== search \"compiler\" ==");
    for line in search("compiler", text) {
        println!("  {line}");
    }

    println!("\n== search -i \"RUST\" ==");
    for line in search_case_insensitive("RUST", text) {
        println!("  {line}");
    }

    println!("\n== 単語トップ5 ==");
    for (w, n) in word_frequencies(text, 5) {
        println!("  {w:<10} {n}");
    }

    println!("\n== ToDo ==");
    let mut list = TodoList::parse(include_str!("../todo.txt")).unwrap();
    list.add("復習する");
    list.complete(2).unwrap();
    println!("{}", list.render());
}
