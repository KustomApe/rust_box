// 実行: cargo run -p ch09_closures_iterators --example 01_closures

fn call_with_10<F: Fn(i32) -> i32>(f: F) -> i32 {
    f(10)
}

fn main() {
    // クロージャ = その場で作る無名関数。|引数| 本体
    let double = |x: i32| x * 2;
    let add = |a, b| a + b; // 型は推論される
    println!("double(4) = {}", double(4));
    println!("add(2, 3) = {}", add(2, 3));

    // 周りの変数を「キャプチャ」できる（普通の fn にはできない）
    let offset = 100;
    let shift = |x| x + offset;
    println!("shift(1) = {}", shift(1));
    println!("call_with_10(shift) = {}", call_with_10(shift));

    // FnMut: キャプチャした変数を書き換える
    let mut total = 0;
    let mut accumulate = |x| total += x;
    accumulate(5);
    accumulate(7);
    println!("total = {total}");

    // FnOnce: キャプチャした値を消費する（1回しか呼べない）
    let name = String::from("Ferris");
    let consume = move || name; // name の所有権をクロージャへ移動し、呼ぶと返す
    let got = consume();
    // consume(); // ← 2回目は呼べない
    println!("got = {got}");

    // move: スレッドに渡すときなどに必須（第12章）
    let data = vec![1, 2, 3];
    let print_data = move || println!("data = {data:?}");
    print_data();

    // 標準ライブラリのクロージャ活用例
    let mut v = vec![5, 3, 8, 1];
    v.sort_by(|a, b| b.cmp(a)); // 降順
    println!("降順: {v:?}");
    let opt: Option<i32> = None;
    println!("unwrap_or_else: {}", opt.unwrap_or_else(|| 42));
}
