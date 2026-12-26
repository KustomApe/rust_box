// 第7章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 7` でテストを通そう。
#![allow(unused_variables)]

use std::fmt;
use std::num::ParseIntError;

/// 年齢パースのエラー（演習7-6, 7-7）
#[derive(Debug, PartialEq)]
pub enum AgeError {
    /// 空文字列（空白のみも含む）
    Empty,
    /// 数値として読めない
    NotANumber,
    /// 負の数
    Negative,
    /// 150 より大きい
    TooOld,
}

/// 設定行 "key=value" のパースエラー（演習7-8）
#[derive(Debug, PartialEq)]
pub enum ConfigError {
    /// "=" がない
    MissingEquals,
    /// キーが空
    EmptyKey,
    /// 値が整数でない（元のエラーを保持する）
    BadValue(ParseIntError),
}

/// 演習7-1: 前後の空白を除いてから i32 にパースする。
/// 例: " 42 " => Ok(42)、"abc" => Err(...)
/// ヒント: str::parse::<i32>() は Result<i32, ParseIntError> を返す
pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    todo!()
}

/// 演習7-2: 2つの文字列を整数として足し算する。どちらかが失敗したらそのエラーを返す。
/// `?` 演算子を使ってみよう。
/// 例: ("1", "2") => Ok(3)
pub fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    todo!()
}

/// 演習7-3: 割り算。b が 0 なら Err("division by zero".to_string())
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    todo!()
}

/// 演習7-4: すべての文字列を整数に変換する。1つでも失敗したら最初のエラーを返す。
/// 例: ["1", "2", "3"] => Ok(vec![1, 2, 3])、["1", "x"] => Err(...)
pub fn parse_all(items: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

/// 演習7-5: 文字列の最初の単語の、最初の文字を大文字で返す。
/// 単語がない（空・空白のみ）なら None。`?` は Option にも使える！
/// 例: "hello world" => Some('H')、"   " => None
pub fn initial(s: &str) -> Option<char> {
    todo!()
}

/// 演習7-6: 年齢をパースする。判定は次の順で行う:
/// 1. trim して空なら Err(AgeError::Empty)
/// 2. i64 として読めなければ Err(AgeError::NotANumber)
/// 3. 負なら Err(AgeError::Negative)
/// 4. 150 より大きければ Err(AgeError::TooOld)
/// 5. それ以外は Ok(年齢 as u32)
/// ヒント: map_err でエラーの型を変換できる
pub fn parse_age(s: &str) -> Result<u32, AgeError> {
    todo!()
}

/// 演習7-7: AgeError をユーザー向けに表示できるようにする（Display トレイト）。
/// Empty      => "年齢が入力されていません"
/// NotANumber => "年齢は数字で入力してください"
/// Negative   => "年齢は0以上です"
/// TooOld     => "年齢が大きすぎます"
/// ヒント: write!(f, "...")
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// 演習7-8（発展・その1）: ParseIntError を ConfigError に自動変換できるようにする。
/// これを実装すると、ConfigError を返す関数の中で parse()? が使えるようになる。
impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        todo!()
    }
}

/// 演習7-8（発展・その2）: "key=value" 形式の行をパースする。キー・値は前後の空白を除く。
/// "=" がなければ MissingEquals、キーが空なら EmptyKey、値が整数でなければ BadValue。
/// 例: " port = 8080 " => Ok(("port".to_string(), 8080))
/// ヒント: split_once('=')、ok_or、そして上の From を利用した `?`
pub fn parse_config_line(line: &str) -> Result<(String, i32), ConfigError> {
    todo!()
}
