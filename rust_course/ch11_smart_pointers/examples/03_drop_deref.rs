// 実行: cargo run -p ch11_smart_pointers --example 03_drop_deref
use std::ops::Deref;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop: {}", self.0);
    }
}

struct Wrapper<T>(T);

impl<T> Deref for Wrapper<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn shout(s: &str) {
    println!("{}!", s.to_uppercase());
}

fn main() {
    println!("--- Drop の順番 ---");
    {
        let _x = Noisy("x");
        let _y = Noisy("y");
        println!("  スコープ終わり");
    } // y → x の順（宣言の逆）

    let early = Noisy("early");
    drop(early); // std::mem::drop で早めに破棄
    println!("  early はもう使えない");

    println!("--- Deref ---");
    let w = Wrapper(String::from("hello"));
    println!("len = {}", w.len()); // String のメソッドがそのまま呼べる
    shout(&w); // &Wrapper<String> → &String → &str
}
