// 実行: cargo run -p ch13_project --example 01_args_and_files -- ch13_project/poem.txt
// CLI 作りに必要な std の道具: env::args / fs / process::exit
use std::env;
use std::fs;
use std::process;

fn main() {
    // コマンドライン引数。0 番目はプログラム自身のパス
    let args: Vec<String> = env::args().collect();
    println!("引数: {args:?}");

    let Some(path) = args.get(1) else {
        eprintln!("ファイルパスを指定してください");
        process::exit(1); // 0 以外の終了コード = 失敗
    };

    // ファイルを丸ごと文字列として読む。失敗しうるので Result
    match fs::read_to_string(path) {
        Ok(contents) => {
            println!("--- {path} ({} バイト) ---", contents.len());
            for (i, line) in contents.lines().enumerate() {
                println!("{:>3}: {line}", i + 1);
            }
        }
        Err(e) => {
            eprintln!("読み込み失敗: {e}");
            process::exit(1);
        }
    }

    // 書き込みは fs::write。一時ディレクトリに書いて読み戻してみる
    let tmp = env::temp_dir().join("ch13_example.txt");
    fs::write(&tmp, "hello\nfile\n").expect("書き込み失敗");
    println!("書いて読んだ: {:?}", fs::read_to_string(&tmp).unwrap());
    fs::remove_file(&tmp).unwrap();

    // 環境変数も読める（例: IGNORE_CASE=1 cargo run ...）
    let ignore_case = env::var("IGNORE_CASE").is_ok();
    println!("IGNORE_CASE が設定されている? {ignore_case}");
}
