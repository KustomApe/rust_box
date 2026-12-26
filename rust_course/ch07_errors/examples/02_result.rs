// 実行: cargo run -p ch07_errors --example 02_result
use std::fs;
use std::io;
use std::num::ParseIntError;

// ? 演算子: Ok なら中身を取り出し、Err ならその場で return Err(...)
fn double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.trim().parse()?;
    Ok(n * 2)
}

// ファイル読み込みの例（I/O エラーは io::Error）
fn read_first_line(path: &str) -> Result<String, io::Error> {
    let text = fs::read_to_string(path)?;
    Ok(text.lines().next().unwrap_or("").to_string())
}

fn main() {
    // match で処理
    for input in ["21", "abc"] {
        match double(input) {
            Ok(v) => println!("{input} の2倍 = {v}"),
            Err(e) => println!("{input}: エラー → {e}"),
        }
    }

    // 便利メソッド
    println!("unwrap_or: {}", double("x").unwrap_or(0));
    println!("map: {:?}", double("5").map(|v| v + 1));
    println!("ok(): {:?}", double("x").ok()); // Result → Option

    // ファイル（存在しなければエラーになるだけで落ちない）
    match read_first_line("Cargo.toml") {
        Ok(line) => println!("Cargo.toml の1行目: {line}"),
        Err(e) => println!("読めませんでした: {e}"),
    }
    match read_first_line("no_such_file.txt") {
        Ok(line) => println!("{line}"),
        Err(e) => println!("no_such_file.txt: {e} (種類: {:?})", e.kind()),
    }
}
