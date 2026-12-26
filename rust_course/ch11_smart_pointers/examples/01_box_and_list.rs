// 実行: cargo run -p ch11_smart_pointers --example 01_box_and_list
// Box<T>: 値をヒープに置く。再帰的な型を作るのに必須。

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

fn main() {
    // ヒープに 5 を置く。スコープを抜けると自動で解放される
    let b = Box::new(5);
    println!("b = {b}, *b + 1 = {}", *b + 1);

    // 連結リスト 1 → 2 → 3
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{list:?}");

    // 再帰で走査
    fn print_all(l: &List) {
        match l {
            Cons(v, rest) => {
                print!("{v} ");
                print_all(rest);
            }
            Nil => println!("(終わり)"),
        }
    }
    print_all(&list);

    // トレイトオブジェクト: 異なる型を Box<dyn Trait> で同じ Vec に入れる
    let shapes: Vec<Box<dyn Fn(f64) -> f64>> = vec![
        Box::new(|r| 3.14 * r * r),
        Box::new(|a| a * a),
    ];
    for f in &shapes {
        println!("f(2.0) = {}", f(2.0));
    }
}
