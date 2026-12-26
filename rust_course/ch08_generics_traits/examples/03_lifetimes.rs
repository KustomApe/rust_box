// 実行: cargo run -p ch08_generics_traits --example 03_lifetimes

// 戻り値の参照が「どの引数から来たか」をコンパイラに教えるのがライフタイム注釈。
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// 参照をフィールドに持つ構造体にもライフタイムが必要
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn part(&self) -> &str {
        self.part
    }
}

// 省略規則: 引数が参照1つだけなら注釈は省略できる
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn main() {
    let s1 = String::from("長い文字列です");
    let result;
    {
        let s2 = String::from("短い");
        result = longest(&s1, &s2);
        println!("長い方: {result}");
    }
    // ↓ s2 はもう破棄されているので、ここで result を使うとコンパイルエラー
    // println!("{result}");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().unwrap();
    let ex = Excerpt { part: first };
    println!("抜粋: {}", ex.part());
    println!("最初の単語: {}", first_word(&novel));

    // 'static: プログラム終了まで生きる参照（文字列リテラルなど）
    let s: &'static str = "ずっと有効";
    println!("{s}");
}
