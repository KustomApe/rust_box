// 結合テスト: tests/ ディレクトリのファイルは「外部の利用者」としてクレートを使う。
// そのため pub なものしか触れない。
use ch10_modules_testing::bank::Account;
use ch10_modules_testing::geometry::{self, utils};
use ch10_modules_testing::*;

#[test]
fn ex10_1_square() {
    // pub use で再公開されているので短いパスで使える
    let s = Square { side: 3.0 };
    assert_eq!(s.area(), 9.0);
    assert_eq!(s.perimeter(), 12.0);
    // フルパスでも使える
    let s2 = geometry::shapes::Square { side: 1.5 };
    assert_eq!(s2.area(), 2.25);
}

#[test]
fn ex10_2_round_and_circle() {
    assert_eq!(utils::round2(3.14159), 3.14);
    assert_eq!(utils::round2(2.005_1), 2.01);
    assert_eq!(geometry::circle_area(1.0), 3.14);
    assert_eq!(geometry::circle_area(2.0), 12.57);
}

#[test]
fn ex10_3_bank() {
    let mut a = Account::new("Ferris");
    assert_eq!(a.owner(), "Ferris");
    assert_eq!(a.balance(), 0);
    a.deposit(1000);
    assert_eq!(a.balance(), 1000);
    assert_eq!(a.withdraw(300), Ok(()));
    assert_eq!(a.balance(), 700);
    assert_eq!(a.withdraw(701), Err("残高不足".to_string()));
    assert_eq!(a.balance(), 700);
    // a.balance = 999; // ← フィールドが非公開なのでコンパイルエラーになる
}

#[test]
fn ex10_4_leap_year() {
    assert!(is_leap_year(2024));
    assert!(is_leap_year(2000));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2023));
}

#[test]
fn ex10_5_divide() {
    assert_eq!(divide(10, 3), 3);
    assert_eq!(divide(-8, 2), -4);
}

// panic することを期待するテスト
#[test]
#[should_panic(expected = "ゼロ除算")]
fn ex10_5_divide_by_zero() {
    divide(1, 0);
}

#[test]
fn ex10_6_fizzbuzz() {
    let v: Vec<String> = (1..=15).map(fizzbuzz).collect();
    assert_eq!(v[0], "1");
    assert_eq!(v[2], "Fizz");
    assert_eq!(v[4], "Buzz");
    assert_eq!(v[14], "FizzBuzz");
}

// Result を返すテストも書ける（? が使える）
#[test]
fn ex10_3_bank_with_question_mark() -> Result<(), String> {
    let mut a = Account::new("Crab");
    a.deposit(50);
    a.withdraw(20)?;
    a.withdraw(30)?;
    assert_eq!(a.balance(), 0);
    Ok(())
}
