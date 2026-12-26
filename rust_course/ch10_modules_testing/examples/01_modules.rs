// 実行: cargo run -p ch10_modules_testing --example 01_modules

// mod でモジュール（名前空間）を作る。中身はデフォルトで非公開(private)。
mod restaurant {
    // pub を付けると外から見える
    pub mod front {
        pub fn add_to_waitlist(name: &str) {
            println!("{name} さんを待ちリストに追加");
            seat(); // 同じモジュール内なら private でも呼べる
        }

        fn seat() {
            println!("  → 席に案内");
        }
    }

    pub mod kitchen {
        pub fn cook(dish: &str) {
            // super:: は親モジュール（restaurant）
            super::log(&format!("{dish} を調理"));
        }
    }

    fn log(msg: &str) {
        println!("[ログ] {msg}");
    }

    // 構造体は「構造体自体」と「各フィールド」で別々に pub を指定する
    pub struct Breakfast {
        pub toast: String,   // 公開: 外から読み書きできる
        fruit: String,       // 非公開: 外からは見えない
    }

    impl Breakfast {
        // 非公開フィールドがあるので、外から作るにはコンストラクタが必要
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast { toast: toast.to_string(), fruit: String::from("桃") }
        }
        pub fn fruit(&self) -> &str {
            &self.fruit
        }
    }

    // enum は pub にすると全バリアントが公開される
    #[allow(dead_code)] // この例では Coffee を使わないので警告を抑制
    pub enum Drink {
        Coffee,
        Tea,
    }
}

// use でパスを短くする
use restaurant::front;
use restaurant::kitchen::cook as make; // as で別名
use restaurant::{Breakfast, Drink};   // まとめて use

fn main() {
    // 絶対パス（crate から）
    crate::restaurant::front::add_to_waitlist("山田");
    // use したので短く書ける
    front::add_to_waitlist("佐藤");
    make("オムレツ");

    let mut b = Breakfast::summer("ライ麦");
    b.toast = String::from("全粒粉"); // pub フィールドは変更可
    // b.fruit = String::from("苺");   // ❌ 非公開フィールドはエラー
    println!("トースト: {}, フルーツ: {}", b.toast, b.fruit());

    // front::seat(); // ❌ 非公開関数はエラー

    let d = Drink::Tea;
    match d {
        Drink::Coffee => println!("コーヒー"),
        Drink::Tea => println!("紅茶"),
    }

    // 標準ライブラリも同じ仕組み
    use std::collections::HashMap;
    let mut m = HashMap::new();
    m.insert("key", 1);
    println!("{m:?}");
}
