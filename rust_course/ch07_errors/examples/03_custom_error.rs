// 実行: cargo run -p ch07_errors --example 03_custom_error
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// アプリ独自のエラー型
#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    OutOfRange(i32),
}

// ユーザー向けの表示
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "数値ではありません ({e})"),
            AppError::OutOfRange(n) => write!(f, "{n} は 1〜100 の範囲外です"),
        }
    }
}

// std::error::Error を実装すると Box<dyn Error> に入れられる
impl Error for AppError {}

// From を実装すると ? で自動変換される
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

fn parse_score(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.parse()?; // ParseIntError → AppError に自動変換
    if !(1..=100).contains(&n) {
        return Err(AppError::OutOfRange(n));
    }
    Ok(n)
}

// main も Result を返せる。Box<dyn Error> は「何らかのエラー」
fn main() -> Result<(), Box<dyn Error>> {
    for s in ["80", "abc", "200"] {
        match parse_score(s) {
            Ok(n) => println!("{s}: OK ({n})"),
            Err(e) => println!("{s}: エラー: {e}"),
        }
    }

    let total = parse_score("50")? + parse_score("30")?;
    println!("合計: {total}");
    Ok(())
}
