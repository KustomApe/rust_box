// 第1章 模範解答

pub fn greeting() -> String {
    String::from("Hello, Rust!")
}

pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b // 最後の式（セミコロンなし）が戻り値になる
}
