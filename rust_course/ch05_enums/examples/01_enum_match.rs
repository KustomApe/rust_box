// 実行: cargo run -p ch05_enums --example 01_enum_match

// 「いずれか1つ」を表す型 = 列挙型（enum）
#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(String), // データを持つバリアント（州の名前）
}

fn value_in_cents(coin: &Coin) -> u32 {
    // match は全パターンを網羅しないとコンパイルエラーになる
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("  {state} 州の25セント硬貨！");
            25
        }
    }
}

fn main() {
    let coins = [
        Coin::Penny,
        Coin::Dime,
        Coin::Quarter(String::from("Alaska")),
        Coin::Nickel,
    ];
    let mut total = 0;
    for c in &coins {
        let v = value_in_cents(c);
        println!("{:?} => {} セント", c, v);
        total += v;
    }
    println!("合計: {total} セント");

    // match は「式」なので値を返せる。範囲・ガード・_ も使える
    for n in [-3, 0, 7, 42] {
        let label = match n {
            x if x < 0 => "負",
            0 => "ゼロ",
            1..=9 => "1桁",
            _ => "2桁以上",
        };
        println!("{n} は {label}");
    }
}
