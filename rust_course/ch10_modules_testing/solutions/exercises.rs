// 第10章 模範解答

pub mod geometry {
    pub mod shapes {
        pub struct Square {
            pub side: f64,
        }

        impl Square {
            pub fn area(&self) -> f64 {
                self.side * self.side
            }

            pub fn perimeter(&self) -> f64 {
                self.side * 4.0
            }
        }
    }

    pub mod utils {
        pub fn round2(x: f64) -> f64 {
            (x * 100.0).round() / 100.0
        }
    }

    pub fn circle_area(r: f64) -> f64 {
        // self:: は「このモジュール」、super:: は「親モジュール」、crate:: は「クレートのルート」
        self::utils::round2(std::f64::consts::PI * r * r)
    }
}

pub mod bank {
    #[derive(Debug)]
    pub struct Account {
        owner: String,
        balance: u64,
    }

    impl Account {
        pub fn new(owner: &str) -> Self {
            Account {
                owner: owner.to_string(),
                balance: 0,
            }
        }

        pub fn owner(&self) -> &str {
            &self.owner
        }

        pub fn balance(&self) -> u64 {
            self.balance
        }

        pub fn deposit(&mut self, amount: u64) {
            self.balance += amount;
        }

        pub fn withdraw(&mut self, amount: u64) -> Result<(), String> {
            if amount > self.balance {
                return Err(String::from("残高不足"));
            }
            self.balance -= amount;
            Ok(())
        }
    }
}

pub use geometry::shapes::Square;

/// うるう年なら true を返す。
///
/// ```
/// use ch10_modules_testing::is_leap_year;
/// assert!(is_leap_year(2024));
/// assert!(!is_leap_year(1900));
/// ```
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("ゼロ除算");
    }
    a / b
}

pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fizzbuzz_15() {
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }

    #[test]
    fn fizzbuzz_3() {
        assert_eq!(fizzbuzz(3), "Fizz");
    }

    #[test]
    fn fizzbuzz_5() {
        assert_eq!(fizzbuzz(5), "Buzz");
    }

    #[test]
    fn fizzbuzz_7() {
        assert_eq!(fizzbuzz(7), "7");
    }

    // 非公開フィールドも同じクレート内のテストからは見える
    #[test]
    fn bank_private_field() {
        let mut a = bank::Account::new("test");
        a.deposit(10);
        assert_eq!(a.balance(), 10);
    }
}
