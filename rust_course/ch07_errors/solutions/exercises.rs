// 第7章 模範解答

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

pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse::<i32>()
}

pub fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?; // 失敗したらここで Err を return
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("division by zero".to_string());
    }
    Ok(a / b)
}

pub fn parse_all(items: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    let mut out = Vec::new();
    for s in items {
        out.push(s.trim().parse::<i32>()?);
    }
    Ok(out)
    // 別解（第9章）: items.iter().map(|s| s.trim().parse()).collect()
}

pub fn initial(s: &str) -> Option<char> {
    let word = s.split_whitespace().next()?; // None ならここで return None
    let c = word.chars().next()?;
    c.to_uppercase().next()
}

pub fn parse_age(s: &str) -> Result<u32, AgeError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(AgeError::Empty);
    }
    let n: i64 = s.parse().map_err(|_| AgeError::NotANumber)?;
    if n < 0 {
        Err(AgeError::Negative)
    } else if n > 150 {
        Err(AgeError::TooOld)
    } else {
        Ok(n as u32)
    }
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            AgeError::Empty => "年齢が入力されていません",
            AgeError::NotANumber => "年齢は数字で入力してください",
            AgeError::Negative => "年齢は0以上です",
            AgeError::TooOld => "年齢が大きすぎます",
        };
        write!(f, "{msg}")
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadValue(e)
    }
}

pub fn parse_config_line(line: &str) -> Result<(String, i32), ConfigError> {
    let (key, value) = line.split_once('=').ok_or(ConfigError::MissingEquals)?;
    let key = key.trim();
    if key.is_empty() {
        return Err(ConfigError::EmptyKey);
    }
    let value: i32 = value.trim().parse()?; // From により ParseIntError → ConfigError
    Ok((key.to_string(), value))
}
