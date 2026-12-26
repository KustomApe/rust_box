// 第10章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 10` でテストを通そう。
// このファイルには 結合テスト(tests/) だけでなく、ユニットテスト と ドキュメントテスト も含まれている。
#![allow(unused_variables, dead_code)]

/// 図形に関するモジュール
pub mod geometry {
    /// 図形の構造体を集めたサブモジュール
    pub mod shapes {
        /// 正方形
        pub struct Square {
            pub side: f64,
        }

        impl Square {
            /// 演習10-1: 面積を返す。
            pub fn area(&self) -> f64 {
                todo!()
            }

            /// 演習10-1: 周の長さを返す。
            pub fn perimeter(&self) -> f64 {
                todo!()
            }
        }
    }

    /// 便利関数のサブモジュール
    pub mod utils {
        /// 演習10-2: 小数点以下2桁に四捨五入する。
        /// 例: round2(3.14159) => 3.14
        /// ヒント: (x * 100.0).round() / 100.0
        pub fn round2(x: f64) -> f64 {
            todo!()
        }
    }

    /// 演習10-2: 半径 r の円の面積を小数点以下2桁に四捨五入して返す。
    /// ヒント: 同じモジュール内の utils は `utils::round2` や `self::utils::round2` で呼べる
    pub fn circle_area(r: f64) -> f64 {
        todo!()
    }
}

/// 銀行口座モジュール（カプセル化の練習）
pub mod bank {
    /// 口座。フィールドは非公開（pub が付いていない）なので、
    /// モジュールの外からは balance を直接書き換えられない。
    #[derive(Debug)]
    pub struct Account {
        owner: String,
        balance: u64,
    }

    impl Account {
        /// 演習10-3: 残高 0 の口座を作る。
        pub fn new(owner: &str) -> Self {
            todo!()
        }

        /// 演習10-3: 口座名義を返す。
        pub fn owner(&self) -> &str {
            todo!()
        }

        /// 演習10-3: 残高を返す。
        pub fn balance(&self) -> u64 {
            todo!()
        }

        /// 演習10-3: 入金する。
        pub fn deposit(&mut self, amount: u64) {
            todo!()
        }

        /// 演習10-3: 出金する。残高不足なら Err("残高不足") を返し、残高は変えない。
        pub fn withdraw(&mut self, amount: u64) -> Result<(), String> {
            todo!()
        }
    }
}

// よく使うものをクレート直下に再公開（利用者は `ch10_modules_testing::Square` と書ける）
pub use geometry::shapes::Square;

/// 演習10-4: うるう年なら true を返す。
/// - 4で割り切れる年はうるう年
/// - ただし100で割り切れる年はうるう年ではない
/// - ただし400で割り切れる年はうるう年
///
/// ↓ ドキュメントコメント内のコードブロックは「ドキュメントテスト」として実行される！
///
/// ```
/// use ch10_modules_testing::is_leap_year;
/// assert!(is_leap_year(2024));
/// assert!(!is_leap_year(1900));
/// ```
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}

/// 演習10-5: a / b を返す。b が 0 のときは "ゼロ除算" というメッセージで panic する。
/// ヒント: panic!("ゼロ除算")
pub fn divide(a: i32, b: i32) -> i32 {
    todo!()
}

/// 演習10-6: FizzBuzz。
/// 3の倍数なら "Fizz"、5の倍数なら "Buzz"、両方なら "FizzBuzz"、それ以外は数字の文字列。
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

// ===== ユニットテスト =====
// `#[cfg(test)]` のモジュールは `cargo test` のときだけコンパイルされる。
// 同じファイル内にあるので、非公開(private)の関数もテストできる。
#[cfg(test)]
mod tests {
    use super::*; // 親モジュール（このファイル）の要素をすべて使えるようにする

    #[test]
    fn fizzbuzz_15() {
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }

    // 演習10-6: 3, 5, 7 のケースのテストを自分で追加してみよう！
    // #[test]
    // fn fizzbuzz_3() { ... }
}
