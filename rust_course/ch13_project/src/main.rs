// 第13章 CLI のエントリポイント
// main.rs は「引数を受け取ってライブラリを呼び、結果を表示する」だけにする。
// ロジックはすべて lib 側（src/exercises.rs）に置くことでテストしやすくなる。
//
// 実行例:
//   cargo run -p ch13_project -- stats ch13_project/poem.txt
//   cargo run -p ch13_project -- search rust ch13_project/poem.txt -i

use std::env;
use std::process;

use ch13_project::{parse_args, run, USAGE};

fn main() {
    // 先頭はプログラム名なので skip(1)
    let args: Vec<String> = env::args().skip(1).collect();

    let command = parse_args(&args).unwrap_or_else(|err| {
        eprintln!("引数エラー: {err}\n\n{USAGE}");
        process::exit(2);
    });

    match run(command) {
        Ok(output) => println!("{output}"),
        Err(err) => {
            eprintln!("エラー: {err}");
            process::exit(1);
        }
    }
}
