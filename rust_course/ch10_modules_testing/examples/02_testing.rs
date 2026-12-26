// 実行: cargo run -p ch10_modules_testing --example 02_testing
// テストを実行: cargo test -p ch10_modules_testing --example 02_testing
//
// この例は「テスト対象の関数」と「テスト」を1つのファイルに書いた典型例。

/// 摂氏を華氏に変換する
pub fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// パスワードの強さチェック（8文字以上で数字を含む）
pub fn is_strong(pw: &str) -> bool {
    pw.chars().count() >= 8 && has_digit(pw)
}

// 非公開のヘルパー関数
fn has_digit(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit())
}

fn main() {
    println!("100℃ = {}℉", c_to_f(100.0));
    println!("'abc' は強い? {}", is_strong("abc"));
    println!("'abcdefg1' は強い? {}", is_strong("abcdefg1"));
    println!("テストは: cargo test -p ch10_modules_testing --example 02_testing");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boiling_point() {
        assert_eq!(c_to_f(100.0), 212.0);
    }

    #[test]
    fn freezing_point() {
        // 浮動小数点は誤差があるので差で比較するのが安全
        assert!((c_to_f(0.0) - 32.0).abs() < 1e-9);
    }

    #[test]
    fn private_fn_can_be_tested() {
        assert!(has_digit("a1"));
        assert!(!has_digit("abc"));
    }

    #[test]
    fn strong_password() {
        assert!(is_strong("password1"), "数字入り8文字以上は強いはず");
        assert!(!is_strong("password"));
        assert_ne!(is_strong("short1"), true);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn panics() {
        let v: Vec<i32> = vec![];
        let _ = v[0];
    }

    #[test]
    #[ignore] // 重いテストなどは普段スキップ。`cargo test -- --ignored` で実行
    fn slow_test() {
        assert_eq!(1 + 1, 2);
    }
}
