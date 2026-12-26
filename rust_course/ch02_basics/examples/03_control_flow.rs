// 実行: cargo run -p ch02_basics --example 03_control_flow
fn main() {
    // --- if は式 ---
    let n = 7;
    let kind = if n % 2 == 0 { "偶数" } else { "奇数" };
    println!("{n} は{kind}");

    // --- loop: 無限ループ。break で値を返せる ---
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 10 {
            break count * 2;
        }
    };
    println!("loop の結果: {result}");

    // --- ラベル付きループ ---
    'outer: for i in 0..3 {
        for j in 0..3 {
            if i + j == 3 {
                println!("i={i}, j={j} で外側ごと抜ける");
                break 'outer;
            }
        }
    }

    // --- while ---
    let mut k = 3;
    while k > 0 {
        println!("{k}...");
        k -= 1;
    }
    println!("発射！");

    // --- for と範囲 ---
    for i in 1..4 {
        print!("{i} "); // 1 2 3（4は含まない）
    }
    println!();
    for i in (1..=3).rev() {
        print!("{i} "); // 3 2 1
    }
    println!();

    // --- 配列を for で回す ---
    let fruits = ["りんご", "みかん", "ぶどう"];
    for (i, f) in fruits.iter().enumerate() {
        println!("{i}: {f}");
    }

    // --- 関数呼び出し ---
    println!("square(9) = {}", square(9));
}

fn square(x: i32) -> i32 {
    x * x
}
