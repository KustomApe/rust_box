use ch07_errors::*;

#[test]
fn ex7_1_parse_number() {
    assert_eq!(parse_number(" 42 "), Ok(42));
    assert_eq!(parse_number("-7"), Ok(-7));
    assert!(parse_number("abc").is_err());
    assert!(parse_number("").is_err());
}

#[test]
fn ex7_2_add_strings() {
    assert_eq!(add_strings("1", "2"), Ok(3));
    assert!(add_strings("1", "x").is_err());
    assert!(add_strings("y", "2").is_err());
}

#[test]
fn ex7_3_divide() {
    assert_eq!(divide(10, 3), Ok(3));
    assert_eq!(divide(1, 0), Err("division by zero".to_string()));
}

#[test]
fn ex7_4_parse_all() {
    assert_eq!(parse_all(&["1", "2", "3"]), Ok(vec![1, 2, 3]));
    assert_eq!(parse_all(&[]), Ok(vec![]));
    assert!(parse_all(&["1", "x", "3"]).is_err());
}

#[test]
fn ex7_5_initial() {
    assert_eq!(initial("hello world"), Some('H'));
    assert_eq!(initial("  rust"), Some('R'));
    assert_eq!(initial("   "), None);
    assert_eq!(initial(""), None);
}

#[test]
fn ex7_6_parse_age() {
    assert_eq!(parse_age(" 30 "), Ok(30));
    assert_eq!(parse_age("0"), Ok(0));
    assert_eq!(parse_age("150"), Ok(150));
    assert_eq!(parse_age("  "), Err(AgeError::Empty));
    assert_eq!(parse_age("abc"), Err(AgeError::NotANumber));
    assert_eq!(parse_age("-1"), Err(AgeError::Negative));
    assert_eq!(parse_age("151"), Err(AgeError::TooOld));
}

#[test]
fn ex7_7_display() {
    assert_eq!(AgeError::Empty.to_string(), "年齢が入力されていません");
    assert_eq!(AgeError::NotANumber.to_string(), "年齢は数字で入力してください");
    assert_eq!(AgeError::Negative.to_string(), "年齢は0以上です");
    assert_eq!(AgeError::TooOld.to_string(), "年齢が大きすぎます");
}

#[test]
fn ex7_8_from() {
    let e = "x".parse::<i32>().unwrap_err();
    assert_eq!(ConfigError::from(e.clone()), ConfigError::BadValue(e));
}

#[test]
fn ex7_8_parse_config_line() {
    assert_eq!(parse_config_line(" port = 8080 "), Ok(("port".to_string(), 8080)));
    assert_eq!(parse_config_line("x=-1"), Ok(("x".to_string(), -1)));
    assert_eq!(parse_config_line("port 8080"), Err(ConfigError::MissingEquals));
    assert_eq!(parse_config_line(" = 1"), Err(ConfigError::EmptyKey));
    assert!(matches!(parse_config_line("port=abc"), Err(ConfigError::BadValue(_))));
}
